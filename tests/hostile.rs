//! Input nobody means well: generated text, every combination, every limit.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::{str::FromStr, time::Instant};

use zerez::{
    Certificate, CertificateNumber, ConnectionPoint, Kind, Number, Plant, Power, PowerError, Proof, Reason,
    Status, UnitNumber, Use, ValidUntil, Verdict, Voltage, civil::date,
};

/// A small generator (xorshift), so that a failure can be repeated.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % n as u64).unwrap()
    }
}

/// Parses with everything; what is accepted must print and parse back.
fn check(text: &str) {
    if let Ok(number) = text.parse::<Number>() {
        assert_eq!(number.to_string().parse(), Ok(number));
        assert_eq!(number.to_string(), text.trim().to_ascii_uppercase());
    }
    let number = text.parse::<Number>();
    assert_eq!(text.parse::<CertificateNumber>().ok().map(Number::from), number.ok().filter(is_certificate));
    assert_eq!(text.parse::<UnitNumber>().ok().map(Number::from), number.ok().filter(|n| !is_certificate(n)));
    if let Ok(power) = text.parse::<Power>() {
        assert_eq!(power.to_string().parse(), Ok(power));
    }
    let _ = (Status::from_register(text), Kind::from_register(text));
}

fn is_certificate(number: &Number) -> bool {
    matches!(number, Number::Certificate(_))
}

#[test]
fn generated_text() {
    const SEEDS: [&str; 7] = [
        "ZE-R018-RV36-0001",
        "ze-r018-rv36",
        " 269.900 ",
        "18446744073709.551615",
        "gültig (erweitert durch ZE-R018-RV36)",
        "zurückgezogen (nicht ersetzt)",
        "ungültig",
    ];
    const CHARS: [char; 16] =
        ['Z', 'e', '-', '0', '9', '.', ',', ' ', '\u{1b}', '\0', 'ü', 'İ', '–', '٣', '\u{202e}', '😀'];
    let run = |seed| {
        let mut random = Random(seed);
        for _ in 0..50_000 {
            let mut text: Vec<char> = SEEDS[random.below(SEEDS.len())].chars().collect();
            for _ in 0..random.below(4) {
                let at = random.below(text.len() + 1);
                let c = CHARS[random.below(CHARS.len())];
                match random.below(3) {
                    0 => text.insert(at, c),
                    1 if at < text.len() => text[at] = c,
                    _ => text.truncate(at),
                }
            }
            check(&text.into_iter().collect::<String>());
        }
    };
    std::thread::scope(|threads| {
        for seed in 1..=4 {
            threads.spawn(move || run(seed));
        }
    });
}

#[test]
fn very_long_text_ends_early() {
    for piece in ["ZE-R018-RV36-0001", "0", "9", "1.0", " ", "ü"] {
        check(&piece.repeat(1_000_000));
    }
    assert_eq!("0".repeat(1_000_000).parse::<Power>(), Err(PowerError::TooLarge));
}

fn message<T: FromStr<Err: ToString>>(text: &str) -> String {
    text.parse::<T>().err().unwrap().to_string()
}

#[test]
fn a_message_holds_one_escaped_character() {
    assert_eq!(
        message::<UnitNumber>("ZE\u{1b}[31msecret"),
        "character 3: expected a hyphen `-`, found `\\u{1b}`"
    );
    assert_eq!(message::<Number>("\u{202e}ZE"), "character 1: expected `Z`, found `\\u{202e}`");
    assert_eq!(
        message::<Power>("1\u{7}secret"),
        "character 2: expected kilowatts, such as 269.9, found `\\u{7}`"
    );
}

#[test]
fn power_is_exact_or_refused() {
    let power = |text: &str| text.parse::<Power>();
    assert_eq!(power(" 0270.0000000 "), Ok(Power::from_kilowatts(270)));
    assert_eq!(power("269.9"), Ok(Power::from_watts(269_900)));
    assert_eq!(power("0.000001").unwrap().milliwatts(), 1);
    assert_eq!(power("18446744073709.551615").unwrap().milliwatts(), u64::MAX);
    assert_eq!(power("18446744073709.551616"), Err(PowerError::TooLarge));
    assert_eq!(power("18446744073710"), Err(PowerError::TooLarge));
    assert_eq!(power("1.0000001"), Err(PowerError::TooFine));
    assert_eq!(power(""), Err(PowerError::Empty));
    assert_eq!(power("1."), Err(PowerError::Incomplete));
    for wrong in [".5", "-1", "+1", "1e3", "NaN", "1.2.3", "1 000", "1..2", ".", "270 kW", "٣"] {
        assert!(matches!(power(wrong), Err(PowerError::Unexpected { .. })), "{wrong}");
    }
    assert_eq!(
        power("269,9").unwrap_err().to_string(),
        "character 4: write the decimals after a point, not a comma"
    );
}

/// Usable is a short list, written here a second time and in another way than in the library.
#[test]
fn usable_only_when_everything_is_known() {
    let kinds = [Kind::Certificate, Kind::Declaration, Kind::Prototype, Kind::Unknown];
    let statuses = [
        Status::Valid,
        Status::Extended,
        Status::Withdrawn,
        Status::Replaced,
        Status::Expired,
        Status::Invalid,
        Status::Unknown,
    ];
    let day = date(2026, 6, 15);
    let days = [None, Some(date(2026, 6, 14)), Some(day), Some(date(2026, 6, 16))];
    let ends = [
        ValidUntil::Unknown,
        ValidUntil::NoEnd,
        ValidUntil::Day(date(2026, 6, 14)),
        ValidUntil::Day(day),
        ValidUntil::Day(date(2026, 6, 16)),
    ];
    let mut usable = 0;
    for kind in kinds {
        for status in statuses {
            for valid_from in days {
                for valid_until in ends {
                    for purpose in [Use::FirstConnection, Use::InOperation] {
                        let certificate = Certificate { kind, status, valid_from, valid_until };
                        let got = certificate.usable_for(purpose, day);
                        let current = matches!(status, Status::Valid | Status::Extended);
                        let expected = kind == Kind::Certificate
                            && match purpose {
                                Use::FirstConnection => {
                                    current
                                        && valid_from.is_some_and(|d| d <= day)
                                        && match valid_until {
                                            ValidUntil::Day(end) => end >= day,
                                            ValidUntil::NoEnd => true,
                                            ValidUntil::Unknown => false,
                                        }
                                }
                                Use::InOperation => {
                                    (current || status == Status::Expired) && valid_from != days[3]
                                }
                            };
                        assert_eq!(got.verdict == Verdict::Usable, expected, "{certificate:?} {purpose:?}");
                        usable += usize::from(expected);
                        // What rests on § 5 says so; what rests on missing knowledge does not.
                        match got.reason {
                            Reason::Expired => assert!(got.citation().is_some()),
                            Reason::Invalid => {
                                assert_eq!(got.citation().is_some(), kind == Kind::Certificate);
                            }
                            _ => assert_eq!(got.citation(), None),
                        }
                    }
                }
            }
        }
    }
    assert_eq!(usable, 2 * 2 * 3 + 3 * 3 * 5);
}

/// What must hold between two answers, whatever the limits are.
#[test]
fn proofs_agree_with_each_other() {
    // Every limit, one step to each side.
    let near = [0, 800_000, 135_000_000, 270_000_000, 365_000_000, 500_000_000]
        .map(|milliwatts: u64| [milliwatts.saturating_sub(1), milliwatts, milliwatts + 1]);
    let powers: Vec<Power> = near.concat().into_iter().map(kilowatts).collect();
    let weight = |proof| match proof {
        Proof::UnitCertificates => 0,
        Proof::UnitCertificatesAndProtectionTest => 1,
        _ => 2,
    };
    for voltage in [Voltage::Low, Voltage::Medium] {
        for &solar in powers.iter().filter(|power| **power >= Power::from_kilowatts(135)) {
            for &storage in &powers {
                for &feed_in in &powers {
                    let point = |non_synchronous, storage, synchronous, feed_in| {
                        ConnectionPoint { synchronous, non_synchronous, storage, feed_in, voltage }
                            .proof(Plant::NonSynchronous)
                            .unwrap()
                    };
                    let proof = point(solar, storage, Power::ZERO, feed_in);
                    // The total counts, not which other plant has it.
                    let moved = point(solar, Power::ZERO, storage, feed_in);
                    assert_eq!(weight(proof), weight(moved));
                    // More power never needs less.
                    for &more in powers.iter().filter(|power| **power >= storage) {
                        assert!(weight(point(solar, more, Power::ZERO, feed_in)) >= weight(proof));
                    }
                    for &more in powers.iter().filter(|power| **power >= feed_in) {
                        assert!(weight(point(solar, storage, Power::ZERO, more)) >= weight(proof));
                    }
                    // Without the excess, the simpler proof is enough; with a bit of it left, not.
                    if let Proof::PlantCertificate { excess, .. } = proof {
                        let less = |power: Power, by: u64| kilowatts(power.milliwatts() - by);
                        let (over_feed, over) = (excess.feed_in.milliwatts(), excess.installed.milliwatts());
                        assert!(over_feed + over > 0);
                        if storage.milliwatts() >= over {
                            let inside = |feed: u64, installed: u64| {
                                weight(point(
                                    solar,
                                    less(storage, installed),
                                    Power::ZERO,
                                    less(feed_in, feed),
                                )) < 2
                            };
                            assert!(inside(over_feed, over));
                            assert!(over_feed == 0 || !inside(over_feed - 1, over));
                            assert!(over == 0 || !inside(over_feed, over - 1));
                        }
                    }
                }
            }
        }
    }
}

fn kilowatts(milliwatts: u64) -> Power {
    format!("{}.{:06}", milliwatts / 1_000_000, milliwatts % 1_000_000).parse().unwrap()
}

#[test]
fn numbers_sort_as_they_print() {
    let texts =
        ["ZE-0000-0000", "ZE-0000-0000-0000", "ZE-0000-0000-9999", "ZE-0000-000A", "ZE-A000-0000-0001"];
    let mut numbers: Vec<Number> = texts.iter().rev().map(|t| t.parse().unwrap()).collect();
    numbers.sort();
    assert_eq!(numbers.iter().map(ToString::to_string).collect::<Vec<_>>(), texts);
    assert_eq!(format!("{:>14}|{:?}", numbers[0], numbers[0]), "  ZE-0000-0000|Number(ZE-0000-0000)");
}

#[cfg(feature = "serde")]
#[test]
fn serde_uses_text() {
    let unit: UnitNumber = "ZE-R018-RV36-0001".parse().unwrap();
    let power: Power = "269.9".parse().unwrap();
    let json = serde_json::to_string(&(unit, unit.certificate(), Number::Unit(unit), power)).unwrap();
    assert_eq!(json, r#"["ZE-R018-RV36-0001","ZE-R018-RV36","ZE-R018-RV36-0001","269.9"]"#);
    let back: (UnitNumber, CertificateNumber, Number, Power) = serde_json::from_str(&json).unwrap();
    assert_eq!(back, (unit, unit.certificate(), Number::Unit(unit), power));
    // A JSON number is a float for many readers.
    let error = serde_json::from_str::<Power>("269.9").unwrap_err().to_string();
    assert!(error.contains("expected kilowatts as text"), "{error}");
    let error = serde_json::from_str::<UnitNumber>("\"ZE\"").unwrap_err().to_string();
    assert!(error.starts_with("too short: expected a hyphen"), "{error}");
}

/// `just speed`
#[test]
#[ignore = "needs release mode"]
fn a_million_numbers_in_a_second() {
    let number = |i: u32| format!("ze-{:04x}-{:04X}-{:04}", i >> 16, i & 0xFFFF, i % 10_000);
    let texts: Vec<String> = (0..1_000_000).map(number).collect();
    let start = Instant::now();
    let parsed = texts.iter().filter(|t| t.parse::<UnitNumber>().is_ok()).count();
    let time = start.elapsed();
    println!("{parsed} numbers in {time:?}");
    assert_eq!(parsed, texts.len());
    assert!(time.as_secs() < 1);
}
