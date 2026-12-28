//! The case files in `tests/cases`, which the Python package runs too.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::fmt::Debug;

use zerez::{
    Certificate, CertificateNumber, ConnectionPoint, Document, Eaav, Kind, Number, Plant, Proof, Status,
    UnitNumber, Use, ValidUntil, Voltage, civil::date,
};

/// The rows without the heading, each with `N` columns.
fn rows<const N: usize>(file: &'static str) -> Vec<[&'static str; N]> {
    file.lines().skip(1).map(|line| line.split('\t').collect::<Vec<_>>().try_into().unwrap()).collect()
}

fn unquote(text: &str) -> &str {
    text.strip_prefix('"').unwrap().strip_suffix('"').unwrap()
}

/// `UnitCertificates` as `unit_certificates`: the name in Python and in the case files.
fn snake(value: impl Debug) -> String {
    let mut name = String::new();
    for c in format!("{value:?}").chars().take_while(|c| c.is_alphabetic()) {
        if c.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(c.to_lowercase());
    }
    name
}

#[test]
fn numbers() {
    for [kind, input, result, text] in rows(include_str!("cases/numbers.tsv")) {
        let input = unquote(input);
        let got = match kind {
            "certificate" => input.parse::<CertificateNumber>().map(|n| n.to_string()),
            "unit" => input.parse::<UnitNumber>().map(|n| n.to_string()),
            "either" => input.parse::<Number>().map(|n| n.to_string()),
            _ => panic!("{kind}"),
        };
        let expected = if result == "ok" { Ok(text.into()) } else { Err(text.into()) };
        assert_eq!(got.map_err(|e| e.to_string()), expected, "{kind} {input:?}");
    }
}

fn connection_point(
    synchronous: &str,
    non_synchronous: &str,
    storage: &str,
    feed_in: &str,
    voltage: &str,
) -> ConnectionPoint {
    ConnectionPoint {
        synchronous: synchronous.parse().unwrap(),
        non_synchronous: non_synchronous.parse().unwrap(),
        storage: storage.parse().unwrap(),
        feed_in: feed_in.parse().unwrap(),
        voltage: match voltage {
            "low" => Voltage::Low,
            "medium" => Voltage::Medium,
            "high" => Voltage::High,
            _ => panic!("{voltage}"),
        },
    }
}

#[test]
fn proofs() {
    for row in rows(include_str!("cases/proofs.tsv")) {
        let [synchronous, non_synchronous, storage, feed_in, voltage, plant, ..]: [&str; 12] = row;
        let [.., plant_type, proof, citation, over_feed, over_installed, disputed] = row;
        let point = connection_point(synchronous, non_synchronous, storage, feed_in, voltage);
        let plant = match plant {
            "synchronous" => Plant::Synchronous,
            "non_synchronous" => Plant::NonSynchronous,
            "storage" => Plant::Storage,
            _ => panic!("{plant}"),
        };
        if plant_type == "error" {
            assert_eq!(point.proof(plant).unwrap_err().to_string(), proof, "{row:?}");
            assert_eq!(point.plant_type(plant).unwrap_err().to_string(), proof, "{row:?}");
            continue;
        }
        let got = point.proof(plant).unwrap();
        assert_eq!(point.plant_type(plant).unwrap().to_string(), plant_type, "{row:?}");
        assert_eq!((snake(got).as_str(), got.citation()), (proof, citation), "{row:?}");
        let expected = match got {
            Proof::PlantCertificate { excess, .. } => {
                [excess.feed_in.to_string(), excess.installed.to_string()]
            }
            _ => ["-", "-"].map(String::from),
        };
        assert_eq!(expected, [over_feed, over_installed], "{row:?}");
        assert_eq!(got.disputed().map_or("-".into(), snake), disputed, "{row:?}");
        assert!(got.to_string().ends_with(&format!("({citation})")), "{got}");
        assert_eq!(got.to_string().contains("ask the grid operator"), disputed != "-", "{got}");
    }
}

#[test]
fn eaav() {
    for row in rows(include_str!("cases/eaav.tsv")) {
        let [synchronous, non_synchronous, storage, feed_in, voltage, eaav, citation] = row;
        let got = connection_point(synchronous, non_synchronous, storage, feed_in, voltage).eaav();
        assert_eq!(got.map_or("-".into(), snake), eaav, "{row:?}");
        assert_eq!(got.map_or("-", Eaav::citation), citation, "{row:?}");
        assert!(got.is_none_or(|got| got.to_string().ends_with(&format!("({citation})"))));
    }
}

#[test]
fn kinds() {
    for [text, kind] in rows(include_str!("cases/kinds.tsv")) {
        assert_eq!(snake(Kind::from_register(unquote(text))), kind, "{text}");
    }
}

#[test]
fn uses() {
    let day = |text: &str| (text != "-").then(|| text.parse().unwrap());
    for row in rows(include_str!("cases/uses.tsv")) {
        let [kind, status, from, until, purpose, on, verdict, reason, citation] = row;
        let certificate = Certificate {
            kind: match kind {
                "certificate" => Kind::Certificate,
                "declaration" => Kind::Declaration,
                "prototype" => Kind::Prototype,
                "unknown" => Kind::Unknown,
                _ => panic!("{kind}"),
            },
            status: Status::from_register(unquote(status)),
            valid_from: day(from),
            valid_until: match until {
                "no_end" => ValidUntil::NoEnd,
                _ => day(until).map_or(ValidUntil::Unknown, ValidUntil::Day),
            },
        };
        let purpose = match purpose {
            "first_connection" => Use::FirstConnection,
            "in_operation" => Use::InOperation,
            _ => panic!("{purpose}"),
        };
        let got = certificate.usable_for(purpose, day(on).unwrap());
        assert_eq!((snake(got.verdict).as_str(), snake(got.reason).as_str()), (verdict, reason), "{row:?}");
        assert_eq!(got.citation().unwrap_or("-"), citation, "{row:?}");
    }
}

/// What a person reads.
#[test]
fn sentences() {
    let point = |solar, storage, feed_in, voltage| connection_point("0", solar, storage, feed_in, voltage);
    let proof = |solar, storage, feed_in, voltage| {
        point(solar, storage, feed_in, voltage).proof(Plant::NonSynchronous).unwrap().to_string()
    };
    const START: &str = "a plant certificate and a declaration of conformity, because ";
    for (got, because) in [
        (
            proof("400", "200", "300", "medium"),
            "feed-in is 30 kW and installed power 100 kW over the limit of the simpler proof (NELEV § 2(2), (2a))",
        ),
        (
            proof("400", "0", "300", "medium"),
            "feed-in is 30 kW over the limit of the simpler proof (NELEV § 2(2), (2a))",
        ),
        (
            proof("400", "0", "270", "low"),
            "installed power is 130 kW over the limit of the simpler proof; ask the grid operator, because \
             VDE-AR-N 4105:2026-03 requires one at low voltage only above 500 kW (NELEV § 2(2), (2a))",
        ),
    ] {
        assert_eq!(got, format!("{START}{because}"));
    }

    const SETTINGS: &str =
        "the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off";
    for (feed_in, storage, rest) in [
        ("270", "0", " (EAAV § 3(1))"),
        ("270", "130", ", and a decoupling protection for the whole connection point (EAAV § 3(1), (2))"),
        (
            "200",
            "130",
            ", a decoupling protection for the whole connection point, and monitoring of the feed-in under the \
             medium-voltage rules, because it is below 54 % of the installed power (EAAV § 3(1), (2))",
        ),
    ] {
        let got = point("270", storage, feed_in, "medium").eaav().unwrap();
        assert_eq!(got.to_string(), format!("{SETTINGS}{rest}"));
    }

    let certificate = Certificate {
        kind: Kind::Certificate,
        status: Status::Valid,
        valid_from: Some(date(2024, 1, 1)),
        valid_until: ValidUntil::Day(date(2026, 12, 31)),
    };
    assert_eq!(
        certificate.usable_for(Use::FirstConnection, date(2027, 1, 1)).to_string(),
        "not usable: the certificate has expired (NELEV § 5(5) s. 2)"
    );
    assert_eq!(
        certificate.usable_for(Use::InOperation, date(2023, 12, 31)).to_string(),
        "a person decides: the certificate is not valid yet"
    );
}

#[test]
fn documents_and_counters() {
    let names = |document: Document| (document.to_string(), document.german());
    assert_eq!(names(Document::PlantCertificate), ("plant certificate".into(), "Anlagenzertifikat"));
    assert_eq!(
        names(Document::ProtectionTest),
        ("test record of the decoupling protection".into(), "Prüfprotokoll für den Entkupplungsschutz")
    );
    assert_eq!("ZE-R018-RV36-0420".parse::<UnitNumber>().unwrap().counter(), 420);
}
