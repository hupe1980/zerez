+++
title = "Certificate status"
description = "Valid, extended, withdrawn, replaced, expired, invalid: what each status means for a first connection and for a plant in operation."
weight = 50
updated = 2026-12-28
[extra]
h1 = "What does a ZEREZ certificate status mean?"
seo = "Expired or invalid? ZEREZ certificate status explained"
+++

An expired certificate still covers a plant in operation, but cannot prove a first connection. An
invalid one does neither. So zerez asks what the certificate is to be used for, and on which day.

| Register says | First connection | Plant in operation |
|---|---|---|
| gültig | usable, inside its dates | usable, from its first day |
| gültig (erweitert durch …) | usable, inside its dates | usable, from its first day |
| abgelaufen | not usable, § 5(5) s. 2 | usable, from its first day, § 5(5) s. 1 |
| zurückgezogen, zurückgezogen (nicht ersetzt) | not usable | a person decides |
| ersetzt, zurückgezogen (ersetzt durch …) | not usable | a person decides |
| ungültig | not usable, § 5(4) | not usable, § 6(2) s. 1 no. 2 |
| anything else | unknown | unknown |

[The lookup](@/docs/register.md) brings status and dates from the register. The English texts of
the register, such as "Valid / Ongoing", "Void" and "Expired / Invalid", are read too; the last one is
"abgelaufen" in German, so it means expired.

```python
from datetime import date
from zerez import Certificate, kind_from_register, status_from_register

certificate = Certificate(
    kind=kind_from_register("Zertifikat"),
    status=status_from_register("gültig"),
    valid_from=date(2024, 1, 1),
    valid_until=date(2026, 12, 31),
)
answer = certificate.usable_for("first_connection", date(2027, 1, 1))

print(answer.verdict, answer.reason, answer.citation)
# not_usable expired NELEV § 5(5) s. 2
```

## Certificates without a last day

Certificates under VDE-AR-N 4105, the low-voltage rules, have a day of issue and **no last day**.
They are the ones the simpler proof needs, so this is common. Say it with `"no_end"`
(`ValidUntil::NoEnd` in Rust):

```python
from datetime import date
from zerez import Certificate

certificate = Certificate(
    kind="certificate",
    status="valid",
    valid_from=date(2024, 5, 17),
    valid_until="no_end",
)
print(certificate.usable_for("first_connection", date(2026, 12, 28)))
# usable: the certificate is valid
```

`None` means that you do not know the last day, and then a person decides.

If such a certificate is "abgelaufen", its manufacturer has marked it, usually because there is a
newer one for the same unit. The reason is then `marked_expired`: look for the newer one. § 5(5)
speaks of periods that have ended, so zerez does not cite it here.

## The details

- **Status and dates both count.** A first connection needs a permitting status and a day inside
  the period. The first and the last day are inside.
- **An unknown date** means a person decides, for a first connection. If your data show
  `1900-01-01`, that is a missing date.
- **Only a certificate is one.** The register also holds "Herstellererklärung" and
  "Prototypenbestätigung"; the field is called "Art des Nachweisdokuments". They lead to "a person
  decides", or to "not usable" if the register marks it invalid.
- **In operation** means that the plant still has the properties the certificate describes. After
  a change that matters, its validity can end (§ 5(1)). Before the certificate's first day a person
  decides (`not_yet_valid`): the plant must have been connected with another one.
- **Putting back into service** at the same connection point, or at a new one the grid operator
  assigned, counts as in operation if the properties are still the same (§ 5(5) s. 3). A move to any
  other point is a first connection.
- **Withdrawn, in operation:** the register's entry should say whether the certificate stays good
  for existing plants. Only a false statement of conformity takes effect for the past.
- **"Verifiziert"** and the like are not a status. They say that manufacturer and certifier
  checked the entry, not that the certificate is valid.
- **"Erweitert"** means that a second certificate adds to this one. Check which of them describes
  your unit.
- **No citation** means that the answer rests on the register's explanation of its statuses, or on
  something missing, not on a sentence of NELEV. "Withdrawn" is not a term of the regulation. For
  "usable", you rely on what the register says: [§ 4(8)](#keep-what-you-read).

## Keep what you read

NELEV § 4(8) lets a user of the register rely on its content, unless they know better or should. If
the answer matters later, store the number, the status, the dates and the time you read them. The
lookup gives you that time as `read_at`.
