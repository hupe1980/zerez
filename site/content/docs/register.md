+++
title = "Ask the register"
description = "Look up certificates in ZEREZ from the command line, Python or Rust, with the verdict for each use."
weight = 55
updated = 2026-12-28
[extra]
h1 = "Look up a certificate in ZEREZ"
seo = "ZEREZ lookup: check certificates in Python and Rust"
+++

Give zerez the numbers of a plant and it reads kind, status and dates from the public register
behind [zerez.net](https://www.zerez.net/), ready for the question
[May it be used?](@/docs/certificate-status.md)

> This is the interface behind the register's own search page. It needs no account, but it is not
> documented and can change at any time. The register's [terms of use](https://www.zerez.net/eula)
> also cover readers without an account. They promise no uninterrupted access and say nothing about
> programs: whether and how you may use the interface is yours to settle with the operator.
>
> There is also [an official
> API](https://www.pv-magazine.de/unternehmensmeldungen/zerez-erweitert-funktionalitaeten-um-digitale-schnittstelle-api-und-erweiterte-datenzugangssteuerung/)
> for registered users. Its documentation is not public, so zerez does not use it.

## Without code

```console
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```

It takes many numbers, or `-` for one on each line of standard input. A certificate number
gives all its units. If a certificate was replaced, the answer names the next one:

```console
$ uvx zerez lookup ZE-BSXS-WN2U-0001
ZE-BSXS-WN2U-0001: SPI350K-B-H, Xiamen Kehua Digital Energy Tech Co.,Ltd., 355 kW
  Certificate, Withdrawn (replaced by), from 2024-03-22, until 2029-03-21
  VDE-AR-N 4110:2023-09, VDE-AR-N 4120:2018-11
  replaced by ZE-BSXS-GFZP
```

For a spreadsheet, add `--csv result.csv`. `zerez search` finds entries by words in the model, the
holder or a number. [Command line](@/docs/command.md) has the options and exit codes.

## Python

```python
from datetime import date
from zerez.register import Register

register = Register()
known, expired, missing = register.units(
    ["ZE-03XE-6IF6-0001", "ZE-0GUN-NXIT-0001", "ZE-ZZZZ-ZZZZ-0001"]
)

print(known.model, known.max_active_power, known.technical_rules)
# PIKO CI 100 100 VDE-AR-N 4105:2018-11
print(expired.certificate.usable_for("first_connection", date(2026, 12, 28)))
# not usable: the certificate has expired (NELEV § 5(5) s. 2)
print(missing)
# None
```

The answer has the order of your numbers, with `None` for one the register does not have. `unit`,
`certificate`, `search` and `links` are the other questions; `links` says which certificate replaces
or extends one.

## Rust

The feature `client` is off by default:

```sh
cargo add zerez --features client
```

```rust,no_run
use zerez::{Client, Use, civil::date};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let numbers = ["ZE-03XE-6IF6-0001".parse()?, "ZE-0GUN-NXIT-0001".parse()?];
    let day = date(2026, 12, 28);

    for (number, entry) in numbers.iter().zip(Client::new().units(&numbers)?) {
        match entry {
            Some(entry) => {
                let usability = entry.certificate.usable_for(Use::FirstConnection, day);
                println!("{number}: {}, {usability}", entry.model);
            }
            None => println!("{number}: not registered"),
        }
    }
    Ok(())
}
```

The client blocks and uses the TLS of the operating system. On Linux, building needs the headers of
OpenSSL (`libssl-dev`).

## What an entry holds

| Field | Meaning |
|---|---|
| `unit` | The number |
| `certificate` | Kind, status, first and last day, for `usable_for` |
| `kind_text`, `status_text` | What the register wrote, in its English words |
| `model`, `holder`, `category` | The product and who holds the certificate |
| `max_active_power` | In kW, if the register names it |
| `technical_rules` | The rules and editions, as the register names them |
| `low_voltage_rules` | Whether the register marks it as issued under VDE-AR-N 4105 |
| `document_number`, `issued` | The certificate on paper |
| `read_at` | When you read it. Keep it: [why](@/docs/certificate-status.md#keep-what-you-read) |

Compare model and rules with the plant yourself. A valid certificate for another inverter proves
nothing.

## What zerez reads into the dates

- **1900-01-01** is how the register stores a missing date. It becomes "unknown", never a date.
- **Certificates under VDE-AR-N 4105 alone** have no last day. The register then repeats the first
  day, or leaves it empty. zerez says `no_end`, and takes the day of issue as the first.
- **Days** are days in Germany.

## No answer is not "not registered"

| What happened | Python | Rust |
|---|---|---|
| The register does not have the number | `None` | `None` |
| No connection, a timeout, an HTTP error | `RegisterError`, reason `"unavailable"` | `RegisterError::Unavailable` |
| The register refused the question | `RegisterError`, reason `"refused"` | `RegisterError::Refused` |
| The interface has changed | `RegisterError`, reason `"changed"` | `RegisterError::Changed` |
| Fewer entries came than match | `RegisterError`, reason `"incomplete"` | `RegisterError::Incomplete` |

"Not registered" has more than one cause: a typing error, a manufacturer who has not registered the
certificate, or an invalid certificate whose number the operator has
[reset](https://www.zerez.net/eula) (no. 6.2). Ask the manufacturer.

zerez asks one thing at a time, up to 100 numbers in one request, and never repeats a request by
itself. It keeps nothing: store what you read if you need it again. Only the numbers or words you
ask for are sent.

## Your own HTTP client, or async

Question and answer work without the client of zerez. Send the text as a `POST` request with
`Content-Type: application/json`:

```python
from datetime import UTC, datetime
from zerez import UnitNumber
from zerez.register import ENDPOINT, read_answer, units_queries

for query in units_queries([UnitNumber("ZE-03XE-6IF6-0001")]):
    ...  # POST `query` to ENDPOINT, then read the bytes that come back:
answer = read_answer(b'{"data": {"unitOverview": {"totalCount": 0, "items": []}}}', datetime.now(UTC))
print(answer.total, answer.all())
# 0 []
```

`all` gives the entries, or an error if the register left some out. `entries` is what came, which is
enough for a search.

In Rust it is the feature `register`, with `register::Query` and `Answer::read`. It needs an
allocator, but no `std` and no TLS.

The server renegotiates TLS 1.2. Clients built on rustls do not support that, and the connection
is reset; use one with the TLS of the system.
