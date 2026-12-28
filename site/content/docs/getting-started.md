+++
title = "Getting started"
description = "Find out in five minutes which NELEV proof a plant in Germany needs: on the command line, in Python or in Rust."
weight = 10
updated = 2026-12-28
[extra]
h1 = "Getting started with zerez"
seo = "Get started with zerez: command line, Python, Rust"
+++

zerez needs five facts about the connection point and answers with the documents and the paragraph.
New to the topic? Read [NELEV and ZEREZ explained](@/docs/background.md) first.

## Say what is behind the connection point

| Field | Meaning |
|---|---|
| `synchronous` | Synchronous generators directly on the grid: many combined heat and power, biogas and hydro plants |
| `non_synchronous` | All other generation: solar, wind, everything behind an inverter |
| `storage` | Batteries |
| `feed_in` | The most that may flow into the grid, as agreed with the grid operator |
| `voltage` | `low`, `medium` (below 110 kV) or `high` (110 kV and above) |

All power is AC active power in kilowatts, **planned and already there**. Write 0 for what there is
not. [What to enter](@/docs/what-to-enter.md) explains the cases that go wrong.

## Without code

With [uv](https://docs.astral.sh/uv/) there is nothing to install:

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 250 --storage 0 --feed-in 250 --voltage low
```

More in [Command line](@/docs/command.md).

## Python

Python 3.11 or newer. There are wheels for Linux, macOS and Windows, and no dependencies.

```sh
pip install zerez
```

```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0, non_synchronous=250, storage=0, feed_in=250, voltage="low"
)
proof = point.proof("non_synchronous")

print(point.plant_type("non_synchronous"))
# B
print(proof.documents)
# ('unit_certificates',)
print(proof.citation)
# NELEV § 2(4) s. 1
```

`str(proof)` is the whole answer as one sentence.

`zerez-client` is another project that installs a Python module named `zerez`. Use the two in
separate environments.

## Rust

Rust 1.85 or newer. The crate needs neither `std` nor an allocator.

```sh
cargo add zerez
```

```rust
use zerez::{ConnectionPoint, Plant, PlantType, Power, Proof, Voltage};

let point = ConnectionPoint {
    synchronous: Power::ZERO,
    non_synchronous: Power::from_kilowatts(250),
    storage: Power::ZERO,
    feed_in: Power::from_kilowatts(250),
    voltage: Voltage::Low,
};

assert_eq!(point.plant_type(Plant::NonSynchronous), Ok(PlantType::B));
assert_eq!(point.proof(Plant::NonSynchronous), Ok(Proof::UnitCertificates));
assert_eq!(Proof::UnitCertificates.citation(), "NELEV § 2(4) s. 1");
```
