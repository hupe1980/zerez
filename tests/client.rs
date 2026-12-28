//! The client against a local server that gives recorded answers (`tests/register/`).
#![cfg(feature = "client")]
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::{
    io::{ErrorKind, Read, Write},
    net::{TcpListener, TcpStream},
    thread::JoinHandle,
    time::{Duration, Instant},
};

use zerez::{
    Client, Kind, Status, UnitNumber,
    register::{Answer, RegisterError},
};

const UNITS: &str = include_str!("register/units.json");

/// The next connection; a client that does not ask fails the test instead of blocking it.
fn accept(listener: &TcpListener) -> TcpStream {
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).unwrap();
                return stream;
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                assert!(start.elapsed() < Duration::from_secs(5), "the client did not ask");
                std::thread::sleep(Duration::from_millis(1));
            }
            Err(error) => panic!("{error}"),
        }
    }
}

/// Answers each connection with the next response; gives back what was asked.
fn serve(responses: Vec<(u16, String)>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = format!("http://{}/graphql/", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let answer = |(status, body): (u16, String)| {
            let mut stream = accept(&listener);
            let mut asked = Vec::new();
            let mut buffer = [0; 4096];
            let text = loop {
                let read = stream.read(&mut buffer).unwrap();
                asked.extend(&buffer[..read]);
                let text = String::from_utf8_lossy(&asked).to_string();
                let Some((head, sent)) = text.split_once("\r\n\r\n") else { continue };
                let length = head.to_lowercase();
                let length = length.split("content-length: ").nth(1).unwrap();
                if sent.len() >= length.lines().next().unwrap().parse().unwrap() {
                    break text;
                }
            };
            let length = body.len();
            let head =
                format!("HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n");
            // The client may stop reading a long answer.
            let _ = stream.write_all((head + &body).as_bytes());
            text
        };
        responses.into_iter().map(answer).collect()
    });
    (address, server)
}

fn client(address: &str) -> Client {
    Client::with(address, Duration::from_secs(5))
}

#[test]
fn the_client_keeps_the_order_and_marks_what_is_missing() {
    let (address, server) = serve(vec![(200, UNITS.into())]);
    let numbers = ["ZE-N29R-0PVI-0001", "ZE-ZZZZ-ZZZZ-0001", "ZE-03XE-6IF6-0001", "ZE-N29R-0PVI-0001"]
        .map(|number| number.parse::<UnitNumber>().unwrap());
    let found = client(&address).units(&numbers).unwrap();
    let found: Vec<_> = found.iter().map(|entry| entry.as_ref().map(|entry| entry.unit)).collect();
    assert_eq!(found, [Some(numbers[0]), None, Some(numbers[2]), Some(numbers[0])]);

    let asked = server.join().unwrap();
    assert!(asked[0].starts_with("POST /graphql/ "));
    assert!(asked[0].to_lowercase().contains("content-type: application/json"));
    assert!(asked[0].contains("ZE-ZZZZ-ZZZZ-0001"));
}

#[test]
fn the_client_asks_every_question() {
    let recorded = |text: &str| (200, text.to_string());
    let (address, server) = serve(vec![
        recorded(include_str!("register/certificate.json")),
        recorded(include_str!("register/search.json")),
        recorded(include_str!("register/links.json")),
    ]);
    let client = client(&address);
    assert_eq!(client.certificate("ZE-FAHM-M3SD".parse().unwrap()).unwrap().len(), 3);
    assert_eq!(client.search("sun-30k DEYE").unwrap().total, 6);
    assert!(client.links("ZE-BSXS-WN2U".parse().unwrap()).unwrap().replaced_by.is_some());
    server.join().unwrap();
    // Nobody listens any more.
    assert!(matches!(client.search("x"), Err(RegisterError::Unavailable(_))));
}

#[test]
fn no_answer_is_not_an_empty_answer() {
    let refused = r#"{"errors":[{"message":"no"}]}"#;
    let (address, server) = serve(vec![
        (503, "<html>busy</html>".into()),
        (400, refused.into()),
        (200, " ".repeat(zerez::register::MAX_ANSWER + 1)),
    ]);
    let client = client(&address);
    let ask = || client.unit("ZE-R018-RV36-0001".parse().unwrap()).unwrap_err();
    assert_eq!(ask(), RegisterError::Unavailable("HTTP 503".into()));
    assert_eq!(ask(), RegisterError::Refused("no".into()));
    assert!(matches!(ask(), RegisterError::Unavailable(_)));
    server.join().unwrap();
}

#[test]
fn a_cut_off_answer_is_not_a_short_one() {
    let cut = UNITS.replace("\"totalCount\": 9", "\"totalCount\": 5000");
    let (address, server) = serve(vec![(200, cut); 3]);
    let client = client(&address);
    let incomplete = RegisterError::Incomplete { given: 9, total: 5000 };
    assert_eq!(client.unit("ZE-ZZZZ-ZZZZ-0001".parse().unwrap()).unwrap_err(), incomplete);
    assert_eq!(client.certificate("ZE-FAHM-M3SD".parse().unwrap()).unwrap_err(), incomplete);
    assert_eq!(client.search("x").unwrap().total, 5000);
    server.join().unwrap();
}

/// The other address must not be asked: the server answers one connection only.
#[test]
fn a_redirect_is_not_followed() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/graphql/", listener.local_addr().unwrap());
    let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
    elsewhere.set_nonblocking(true).unwrap();
    let head = format!(
        "HTTP/1.1 307 X\r\nLocation: http://{}/\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{UNITS}",
        elsewhere.local_addr().unwrap(),
        UNITS.len()
    );
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let _ = stream.read(&mut [0; 4096]).unwrap();
        stream.write_all(head.as_bytes()).unwrap();
    });
    let error = client(&address).unit("ZE-N29R-0PVI-0001".parse().unwrap()).unwrap_err();
    assert_eq!(error, RegisterError::Unavailable("HTTP 307".into()));
    server.join().unwrap();
    assert!(elsewhere.accept().is_err());
}

#[test]
fn a_silent_server_ends_at_the_time_limit() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    let client = Client::with(&address, Duration::from_millis(200));
    let start = std::time::Instant::now();
    let error = client.links("ZE-R018-RV36".parse().unwrap()).unwrap_err();
    assert!(matches!(error, RegisterError::Unavailable(_)));
    assert!(start.elapsed() < Duration::from_secs(4));
}

#[test]
fn nothing_is_sent_for_nothing_and_many_numbers_one_after_the_other() {
    // Nobody listens there: any request would be an error.
    let nobody = client("http://127.0.0.1:1/");
    assert_eq!(nobody.units(&[]).unwrap(), []);
    assert_eq!(nobody.search(" \t").unwrap(), Answer::default());

    let empty = r#"{"data":{"unitOverview":{"totalCount":0,"items":[]}}}"#;
    let (address, server) = serve(vec![(200, empty.into()); 3]);
    let numbers = vec!["ZE-R018-RV36-0001".parse().unwrap(); 201];
    assert_eq!(client(&address).units(&numbers).unwrap(), vec![None; 201]);
    assert_eq!(server.join().unwrap().len(), 3);
}

/// Against the real register: `just live`.
#[test]
#[ignore = "asks the real register"]
fn live() {
    let client = Client::new();
    let entry = client.unit("ZE-03XE-6IF6-0001".parse().unwrap()).unwrap().unwrap();
    assert_eq!(entry.certificate.kind, Kind::Certificate);
    assert_ne!(entry.certificate.status, Status::Unknown);
    assert_eq!(client.unit("ZE-ZZZZ-ZZZZ-0001".parse().unwrap()).unwrap(), None);
    let links = client.links("ZE-BSXS-WN2U".parse().unwrap()).unwrap();
    assert!(links.replaced_by.is_some());
}
