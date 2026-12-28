```rust
use zerez::{ConnectionPoint, Plant, Power, Proof, Voltage};

let point = ConnectionPoint {
    synchronous: Power::ZERO,
    non_synchronous: Power::from_kilowatts(270),
    storage: Power::from_kilowatts(130),
    feed_in: Power::from_kilowatts(270),
    voltage: Voltage::Medium,
};
assert_eq!(
    point.proof(Plant::NonSynchronous),
    Ok(Proof::UnitCertificatesAndProtectionTest)
);
```
