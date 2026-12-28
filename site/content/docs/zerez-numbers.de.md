+++
title = "ZEREZ-Nummern"
description = "Wie eine ZEREZ-ID aufgebaut ist, wie Sie ihre Form in Rust und Python prüfen, und was eine wohlgeformte Nummer nicht verrät."
slug = "zerez-id"
weight = 40
updated = 2026-12-28
[extra]
h1 = "Wie ist eine ZEREZ-ID aufgebaut?"
seo = "ZEREZ-ID: Aufbau der Nummern für Zertifikat und Einheit"
+++

Eine ZEREZ-Nummer, oft ZEREZ-ID genannt, besteht aus `ZE-` und zwei Gruppen mit je vier Buchstaben oder
Ziffern. Eine Einheit hat eine dritte Gruppe aus vier Ziffern.

| Nummer | Form | Bezeichnet |
|---|---|---|
| Zertifikat | `ZE-R018-RV36` | einen Eintrag im Register |
| Einheit | `ZE-R018-RV36-0001` | eine Einheit oder Komponente dieses Eintrags |

## Lesen und ausgeben

Groß- und Kleinschreibung sowie Leerzeichen um die Nummer sind egal. Ausgegeben wird sie immer in
derselben Form. Sie eignet sich deshalb als Schlüssel in einer Datenbank.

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

## Fehlermeldungen zum Anzeigen

Die Meldung nennt die Stelle, was dort hingehört und was dort steht. Gezählt wird ab 1.

| Eingabe | Meldung |
|---|---|
| `ZE-R018-RV36-00O1` | character 16: expected a digit, found `O` |
| `ZE–R018-RV36` | character 3: expected a hyphen `-`, found `–` |
| `ZE-R018-RV36` als Einheit | this is a certificate number: a unit number ends with four more digits |

Sie enthält höchstens ein Zeichen der Eingabe; ist es nicht druckbar, steht es dort umschrieben.

## Wohlgeformt heißt nicht registriert

Eine Prüfziffer ist nicht bekannt. Ein Tippfehler kann also eine andere wohlgeformte Nummer ergeben,
und nur das Register weiß, ob es eine Nummer gibt. Eine Nummer beweist auch kein Zertifikat:
Herstellererklärungen und Prototypenbestätigungen bekommen ebenfalls Nummern.

## Welche Nummern eine Anlage braucht

Eine für jede Art von Einheit und Komponente: den Wechselrichter oder Generator und Komponenten mit
eigenem Zertifikat, etwa ein Schutzgerät. Eine Batterie ohne eigenen Wechselrichter hat keine; in
der Regel genügt die Nummer des Wechselrichters, an dem sie hängt. Sicherheitszertifikate einer
Batterie wie UN 38.3 oder IEC 62619 sind keine Einheitenzertifikate
([ZEREZ-FAQ](https://www.zerez.net/faq)).
