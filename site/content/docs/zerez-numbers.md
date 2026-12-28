+++
title = "ZEREZ numbers"
description = "How a ZEREZ ID is built, how to check its form in Rust and Python, and what a well-formed number does not tell you."
weight = 40
updated = 2026-12-28
[extra]
h1 = "How is a ZEREZ ID built?"
seo = "ZEREZ ID: format of certificate and unit numbers"
+++

A ZEREZ number, often called ZEREZ ID, is `ZE-` and two groups of four letters or digits. A unit has a
third group of four digits.

| Number | Form | Names |
|---|---|---|
| Certificate | `ZE-R018-RV36` | One entry of the register |
| Unit | `ZE-R018-RV36-0001` | One unit or component of that entry |

## Parse and print

Any letter case and whitespace around the number are fine. It always prints in one form, so it
can be a key in a database.

```rust
use zerez::{CertificateNumber, Number, UnitNumber};

let unit: UnitNumber = "ze-r018-rv36-0001".parse().unwrap();
let certificate: CertificateNumber = unit.certificate();
assert_eq!(certificate.to_string(), "ZE-R018-RV36");

// Either of the two:
assert_eq!("ZE-R018-RV36".parse(), Ok(Number::Certificate(certificate)));
```

```python
from zerez import UnitNumber, parse_number

unit = UnitNumber("ze-r018-rv36-0001")
print(unit.certificate, unit.counter)
# ZE-R018-RV36 1
print(repr(parse_number("ZE-R018-RV36")))
# CertificateNumber('ZE-R018-RV36')
```

## Errors you can show

The message names the place, what belongs there, and what is there. Positions count from 1.

| Input | Message |
|---|---|
| `ZE-R018-RV36-00O1` | character 16: expected a digit, found `O` |
| `ZE–R018-RV36` | character 3: expected a hyphen `-`, found `–` |
| `ZE-R018-RV36` as a unit | this is a certificate number: a unit number ends with four more digits |

It holds at most one character of the input, escaped if it cannot be printed.

## Well formed is not registered

There is no known check digit. A typing error can give another well-formed number, and only
the register knows whether a number exists. A number does not prove a certificate either:
declarations of manufacturers and confirmations for prototypes get numbers too.

## Which numbers a plant needs

One for each kind of unit and component: the inverter or generator, and components with a certificate
of their own, such as a protection device. A battery without an inverter of its own has none; as a
rule the number of the inverter it is connected to is enough. Safety certificates of a battery, such as
UN 38.3 or IEC 62619, are not unit certificates ([ZEREZ FAQ](https://www.zerez.net/faq)).
