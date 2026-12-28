# zerez

[![crates.io](https://img.shields.io/crates/v/zerez.svg)](https://crates.io/crates/zerez)
[![PyPI](https://img.shields.io/pypi/v/zerez.svg)](https://pypi.org/project/zerez/)
[![docs.rs](https://img.shields.io/docsrs/zerez)](https://docs.rs/zerez)

Before a solar plant, a battery or a wind turbine is connected to the German grid, its operator
has to prove that it meets the technical rules. zerez says **which proof the regulation (NELEV)
asks for**, and names the paragraph. It also checks **ZEREZ numbers**, and says **what a
certificate's status means** for a new or a running plant. If you want, it **looks the
certificate up** in the register. For Rust, Python and the command line.

[Documentation](https://hupe1980.github.io/zerez/) ·
[Deutsch](https://hupe1980.github.io/zerez/de/) ·
[Rust API](https://docs.rs/zerez) ·
[Python package](https://pypi.org/project/zerez/)

## The background in short

- **NELEV** is the regulation on this proof. Up to certain limits, certificates of the inverters and
  other units are enough. Above them the whole plant needs a certificate (Anlagenzertifikat), which
  costs time and money. A single kilowatt can decide.
- **ZEREZ** is the public register of these certificates. Since 1 February 2025 plant operators give
  its numbers (ZEREZ IDs) to the grid operator, who has to use them.

[NELEV and ZEREZ explained](https://hupe1980.github.io/zerez/docs/background/) has the duties, dates
and German terms.

## Which proof does this plant need?

Say what is behind the grid connection point, in kilowatts. No code needed:

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 270 --storage 130 --feed-in 270 --voltage medium
400 kW installed behind the connection point
for every plant: the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off, and a decoupling protection for the whole connection point (EAAV § 3(1), (2))

non_synchronous, type B: a test record of the decoupling protection and valid unit and component certificates, all issued under the low-voltage rules; without them, a plant certificate and a declaration of conformity (NELEV § 2(4) s. 2)
  - Einheiten- und Komponentenzertifikate
  - Prüfprotokoll für den Entkupplungsschutz

storage, type A: what the technical rules ask for (NELEV § 2(1))
```

In Python, `pip install zerez`:

```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0,
    non_synchronous=270,  # solar, wind: planned and already there
    storage=130,
    feed_in="269.9",  # agreed with the grid operator
    voltage="medium",
)
print(point.proof("non_synchronous").documents)
# ('unit_certificates', 'protection_test')
```

In Rust, `cargo add zerez`:

```rust
use zerez::{ConnectionPoint, Plant, Power, Proof, Voltage};

let point = ConnectionPoint {
    synchronous: Power::ZERO,
    non_synchronous: Power::from_kilowatts(300), // solar, wind: planned and already there
    storage: Power::from_kilowatts(100),
    feed_in: Power::from_kilowatts(300),         // agreed with the grid operator
    voltage: Voltage::Medium,
};

match point.proof(Plant::NonSynchronous) {
    Ok(Proof::PlantCertificate { excess, .. }) => {
        // 30 kW less feed-in, and the plant needs no plant certificate.
        assert_eq!(excess.feed_in, Power::from_kilowatts(30));
    }
    other => panic!("{other:?}"),
}
```

Power is AC active power, not module power (kWp), and plants that are already there count.
[What to enter](https://hupe1980.github.io/zerez/docs/what-to-enter/) is worth a minute: a wrong
input is the likeliest mistake.

## Is this a ZEREZ number?

```rust
use zerez::UnitNumber;

let unit: UnitNumber = " ze-r018-rv36-0001 ".parse().unwrap();
assert_eq!(unit.to_string(), "ZE-R018-RV36-0001");
assert_eq!(unit.certificate().to_string(), "ZE-R018-RV36");

let error = "ZE-R018-RV36-00O1".parse::<UnitNumber>().unwrap_err();
assert_eq!(error.to_string(), "character 16: expected a digit, found `O`");
```

A number that parses is well formed. Only the register knows whether it exists.

## May this certificate be used?

"Expired" is not "invalid": an expired certificate cannot prove a first connection, but it still
covers a plant in operation.

```rust
use zerez::{Certificate, Kind, Status, Use, ValidUntil, Verdict, civil::date};

let certificate = Certificate {
    kind: Kind::from_register("Zertifikat"),
    status: Status::from_register("abgelaufen"),
    valid_from: Some(date(2021, 3, 1)),
    valid_until: ValidUntil::Day(date(2026, 2, 28)),
};
let day = date(2026, 12, 28);

assert_eq!(certificate.usable_for(Use::FirstConnection, day).verdict, Verdict::NotUsable);
assert_eq!(certificate.usable_for(Use::InOperation, day).verdict, Verdict::Usable);
```

For a first connection, an unknown status or an unknown date never becomes "usable".

## Ask the register

```console
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```

In Python it is `zerez.register.Register`, in Rust the feature `client`:

```rust,ignore
let entry = zerez::Client::new().unit("ZE-03XE-6IF6-0001".parse()?)?;
```

"Not registered" and "no answer" are different results. The interface is the one behind the
register's own search page: no account, but undocumented. The register's [terms of
use](https://www.zerez.net/eula) do not mention programs: settle your use with its operator. [More
on the lookup](https://hupe1980.github.io/zerez/docs/register/)

## What it does not do

- It does not judge whether a certificate fits the installed unit, or which edition of a
  technical rule applies.
- It is not legal advice, and it is independent of the register. The regulation, the register and
  the grid operator decide.

The [limits and sources](https://hupe1980.github.io/zerez/docs/limits-and-sources/) name every rule,
and the site lists [the three cases where the texts
disagree](https://hupe1980.github.io/zerez/docs/which-proof/#where-the-texts-disagree). The answer
says when that matters.

## The crate

- By default `no_std`, no allocation, no `unsafe`, no network, clock or file, and one dependency:
  [`jiff`](https://crates.io/crates/jiff), for dates.
- Features, all off by default: `client` asks the register, `register` has its questions and
  answers for your own HTTP client, `serde` writes numbers and power as text.
- Rust 1.85 or newer; Python 3.11 or newer.
- Rust and Python run the same table of cases: both sides of every limit, and the worked
  examples of the VDE FNN guide.

## Status

Experimental. Before 1.0 a release can break the API; the [changelog](CHANGELOG.md) lists every
break. [How it is tested](https://hupe1980.github.io/zerez/docs/limits-and-sources/#how-it-is-tested)
says what checks the answers. Report vulnerabilities through the [security policy](SECURITY.md).

## License

Licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), at your option.
