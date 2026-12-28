//! The register's recorded answers (`tests/register/`), read without a network.
#![cfg(feature = "register")]
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use zerez::{
    Kind, Status, Use, ValidUntil, Verdict,
    civil::{Date, date},
    register::{Answer, Links, MAX_ANSWER, Query, RegisterError, Timestamp},
};

const UNITS: &str = include_str!("register/units.json");
const NOW: Timestamp = Timestamp::UNIX_EPOCH;
const TODAY: Date = date(2026, 12, 28);

fn or_dash(text: Option<impl ToString>) -> String {
    text.map_or("-".into(), |text| text.to_string())
}

fn verdict(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Usable => "usable",
        Verdict::NotUsable => "not_usable",
        Verdict::PersonDecides => "person_decides",
        _ => "unknown",
    }
}

/// `tests/cases/register.tsv`, which Python runs too.
#[test]
fn recorded_entries() {
    let answer = Answer::read(UNITS.as_bytes(), NOW).unwrap();
    let expected: Vec<_> = include_str!("cases/register.tsv").lines().skip(1).collect();
    assert_eq!((answer.entries.len(), answer.total), (expected.len(), 9));
    for (entry, expected) in answer.entries.iter().zip(expected) {
        let certificate = entry.certificate;
        let got = [
            entry.unit.to_string(),
            format!("{:?}", certificate.kind).to_lowercase(),
            format!("{:?}", certificate.status).to_lowercase(),
            or_dash(certificate.valid_from),
            match certificate.valid_until {
                ValidUntil::Day(day) => day.to_string(),
                ValidUntil::NoEnd => "no_end".into(),
                ValidUntil::Unknown => "-".into(),
            },
            or_dash(entry.issued),
            or_dash(entry.max_active_power),
            entry.low_voltage_rules.to_string(),
            verdict(certificate.usable_for(Use::FirstConnection, TODAY).verdict).into(),
            verdict(certificate.usable_for(Use::InOperation, TODAY).verdict).into(),
        ];
        assert_eq!(got.join("\t"), expected);
    }
    assert_eq!(answer.entries[0].holder.as_deref(), Some("KOSTAL Industrie Elektrik GmbH & Co. KG"));
    assert_eq!(answer.entries[0].read_at, NOW);
    assert_eq!(answer.entries[0].status_text, "Valid / Ongoing");
}

#[test]
fn links() {
    let read = |text: &str| Links::read(text.as_bytes()).unwrap();
    let links = read(include_str!("register/links.json"));
    assert_eq!(links.replaced_by, Some("ZE-BSXS-GFZP".parse().unwrap()));
    assert_eq!(links.extended_by, None);
    assert_eq!(read(include_str!("register/none.json")), Links::default());
}

/// Midnight in Germany is 22:00 or 23:00 of the day before in UTC.
#[test]
fn days_are_days_in_germany() {
    for (time, day) in [
        ("2031-03-29T23:00:00.000Z", date(2031, 3, 30)),
        ("2031-07-31T22:00:00.000Z", date(2031, 8, 1)),
        ("2031-12-31T22:59:59.000Z", date(2031, 12, 31)),
        ("2031-12-31T23:00:00.000Z", date(2032, 1, 1)),
    ] {
        let text = UNITS.replace("2027-08-04T00:00:00.000Z", time);
        let answer = Answer::read(text.as_bytes(), NOW).unwrap();
        assert_eq!(answer.entries[1].certificate.valid_until, ValidUntil::Day(day), "{time}");
    }
}

/// A certificate under more than the low-voltage rules, or under unnamed ones, has an unknown end
/// if none is there.
#[test]
fn no_end_only_under_the_low_voltage_rules_alone() {
    for rules in ["\"VDE-AR-N 4105:2018-11, VDE-AR-N 4110:2023-09\"", "\"\"", "null"] {
        let text = UNITS.replace("\"VDE-AR-N 4105:2018-11\"", rules);
        let answer = Answer::read(text.as_bytes(), NOW).unwrap();
        for entry in &answer.entries {
            assert_ne!(entry.certificate.valid_until, ValidUntil::NoEnd, "{rules}");
        }
    }
}

#[test]
fn a_changed_answer_is_an_error() {
    let recorded: serde_json::Value = serde_json::from_str(UNITS).unwrap();
    let first = &recorded["data"]["unitOverview"]["items"][0];
    for field in first.as_object().unwrap().keys() {
        let mut missing = recorded.clone();
        missing["data"]["unitOverview"]["items"][0].as_object_mut().unwrap().remove(field);
        let mut other = recorded.clone();
        other["data"]["unitOverview"]["items"][0][field] = serde_json::json!({});
        for changed in [missing, other] {
            match Answer::read(changed.to_string().as_bytes(), NOW) {
                Err(RegisterError::Changed(name)) => assert_eq!(name, field),
                got => panic!("{field}: {got:?}"),
            }
        }
    }
    for text in ["", "<html>", "{}", "[]", "{\"data\":null}", "{\"data\":{\"unitOverview\":null}}"] {
        assert!(matches!(Answer::read(text.as_bytes(), NOW), Err(RegisterError::Changed(_))), "{text}");
        assert!(matches!(Links::read(text.as_bytes()), Err(RegisterError::Changed(_))), "{text}");
    }
    // New words are no error, and never usable.
    let text = UNITS.replace("Valid / Ongoing", "Provisional").replace("\"Certificate\"", "\"Note\"");
    let answer = Answer::read(text.as_bytes(), NOW).unwrap();
    assert_eq!(answer.entries[0].certificate.status, Status::Unknown);
    assert_eq!(answer.entries[0].certificate.kind, Kind::Unknown);
}

#[test]
fn the_limit_is_8_mib() {
    assert_eq!(MAX_ANSWER, 8_388_608);
}

#[test]
fn a_refusal_is_short_and_escaped() {
    let long = "x".repeat(10_000);
    let text = serde_json::json!({"data": null, "errors": [{"message": format!("\u{1b}[31m{long}")}]});
    let error = Answer::read(text.to_string().as_bytes(), NOW).unwrap_err().to_string();
    assert!(error.starts_with("the register refused the query: \\u{1b}[31mxxx"), "{error}");
    assert!(error.len() < 300 && !error.contains('\u{1b}'));
}

/// Quotes and braces in a search stay data.
#[test]
fn words_cannot_change_the_query() {
    let plain: serde_json::Value = serde_json::from_str(Query::search("x").unwrap().body()).unwrap();
    let hostile: serde_json::Value = serde_json::from_str(Query::search("\"}}){x").unwrap().body()).unwrap();
    assert_eq!(plain["query"], hostile["query"]);
    let found = &hostile["variables"]["where"]["and"][0]["or"][0]["modelName"]["contains"];
    assert_eq!(found, "\"}}){x");
    assert_eq!(Query::units(&[]).count(), 0);
    assert_eq!(Query::units(&["ZE-R018-RV36-0001".parse().unwrap(); 201]).count(), 3);
}
