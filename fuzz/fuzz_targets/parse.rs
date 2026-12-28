#![no_main]
//! Every parser on any text: it ends, and what it accepts prints and parses back.

use libfuzzer_sys::fuzz_target;
use zerez::{CertificateNumber, Kind, Number, Power, Status, UnitNumber};

fuzz_target!(|text: &str| {
    let number = text.parse::<Number>();
    match number {
        Ok(Number::Certificate(certificate)) => assert_eq!(text.parse(), Ok(certificate)),
        Ok(Number::Unit(unit)) => assert_eq!(text.parse(), Ok(unit)),
        Err(error) => {
            assert!(error.to_string().len() < 200);
            assert!(text.parse::<CertificateNumber>().is_err() && text.parse::<UnitNumber>().is_err());
        }
    }
    if let Ok(number) = number {
        assert_eq!(number.to_string().parse(), Ok(number));
    }
    match text.parse::<Power>() {
        Ok(power) => assert_eq!(power.to_string().parse(), Ok(power)),
        Err(error) => assert!(error.to_string().len() < 200),
    }
    let _ = (Status::from_register(text), Kind::from_register(text));
});
