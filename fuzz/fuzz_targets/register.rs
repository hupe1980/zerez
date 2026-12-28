#![no_main]
//! No bytes from the register, or from someone in between, crash the reader.
use libfuzzer_sys::fuzz_target;
use zerez::register::{Answer, Links, Timestamp};

fuzz_target!(|body: &[u8]| {
    if let Err(error) = Answer::read(body, Timestamp::UNIX_EPOCH) {
        assert!(!error.to_string().contains(char::is_control));
    }
    let _ = Links::read(body);
});
