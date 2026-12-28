+++
title = "Register abfragen"
description = "Zertifikate in ZEREZ nachschlagen: auf der Kommandozeile, mit Python oder Rust, mit einer Bewertung für jeden Zweck."
slug = "register-abfragen"
weight = 55
updated = 2026-12-28
[extra]
h1 = "Ein Zertifikat in ZEREZ nachschlagen"
seo = "ZEREZ-Abfrage: Zertifikate mit Python und Rust prüfen"
+++

Geben Sie zerez die Nummern einer Anlage. Es liest Art, Status und Daten aus dem öffentlichen Register
hinter [zerez.net](https://www.zerez.net/), passend für die Frage
[Darf es verwendet werden?](@/docs/certificate-status.de.md)

> Das ist die Schnittstelle hinter der Suchseite des Registers. Sie braucht kein Konto, ist aber nicht
> dokumentiert und kann sich jederzeit ändern. Die [Nutzungsbedingungen](https://www.zerez.net/eula) des
> Registers gelten auch ohne Konto. Sie versprechen keinen ununterbrochenen Zugang und sagen nichts über
> Programme: Ob und wie Sie die Schnittstelle nutzen dürfen, klären Sie mit dem Betreiber.
>
> Für registrierte Nutzer gibt es auch [eine offizielle
> API](https://www.pv-magazine.de/unternehmensmeldungen/zerez-erweitert-funktionalitaeten-um-digitale-schnittstelle-api-und-erweiterte-datenzugangssteuerung/).
> Ihre Dokumentation ist nicht öffentlich, deshalb verwendet zerez sie nicht.

## Ohne Programmieren

```console
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```

Das geht mit vielen Nummern auf einmal, oder mit `-` für eine je Zeile der Standardeingabe. Eine
Zertifikatsnummer liefert alle ihre Einheiten. Wurde ein Zertifikat ersetzt, nennt die Antwort das
nächste:

```console
$ uvx zerez lookup ZE-BSXS-WN2U-0001
ZE-BSXS-WN2U-0001: SPI350K-B-H, Xiamen Kehua Digital Energy Tech Co.,Ltd., 355 kW
  Certificate, Withdrawn (replaced by), from 2024-03-22, until 2029-03-21
  VDE-AR-N 4110:2023-09, VDE-AR-N 4120:2018-11
  replaced by ZE-BSXS-GFZP
```

Für eine Tabellenkalkulation ergänzen Sie `--csv ergebnis.csv`. `zerez search` findet Einträge nach
Wörtern in Modell, Inhaber oder Nummer. Optionen und Exit-Codes stehen unter
[Kommandozeile](@/docs/command.de.md).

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

Die Antwort hat die Reihenfolge Ihrer Nummern, mit `None` für eine, die nicht im Register steht.
`unit`, `certificate`, `search` und `links` sind die anderen Fragen; `links` sagt, welches
Zertifikat ein anderes ersetzt oder erweitert.

## Rust

Das Feature `client` ist zunächst ausgeschaltet:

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

Der Client blockiert und nutzt das TLS des Betriebssystems. Unter Linux braucht der Bau die Header von
OpenSSL (`libssl-dev`).

## Was in einem Eintrag steht

| Feld | Bedeutung |
|---|---|
| `unit` | die Nummer |
| `certificate` | Art, Status, erster und letzter Tag, für `usable_for` |
| `kind_text`, `status_text` | was das Register schreibt, in seinen englischen Worten |
| `model`, `holder`, `category` | das Produkt und der Inhaber des Zertifikats |
| `max_active_power` | in kW, falls das Register sie nennt |
| `technical_rules` | die Regeln und Ausgaben, wie das Register sie nennt |
| `low_voltage_rules` | ob das Register es als Zertifikat nach VDE-AR-N 4105 führt |
| `document_number`, `issued` | das Zertifikat auf Papier |
| `read_at` | wann Sie es gelesen haben. Bewahren Sie es auf: [warum](@/docs/certificate-status.de.md#keep-what-you-read) |

Vergleichen Sie Modell und Regeln selbst mit der Anlage. Ein gültiges Zertifikat für einen anderen
Wechselrichter beweist nichts.

## Wie zerez die Daten liest

- **1900-01-01** schreibt das Register, wenn ein Datum fehlt. Daraus wird „unbekannt“, nie ein Datum.
- **Zertifikate allein nach VDE-AR-N 4105** haben keinen letzten Tag. Das Register wiederholt dann den
  ersten oder lässt ihn leer. zerez sagt `no_end` und nimmt den Tag der Ausstellung als ersten.
- **Tage** sind Tage in Deutschland.

## Keine Antwort heißt nicht „nicht registriert“

| Was passiert ist | Python | Rust |
|---|---|---|
| Die Nummer steht nicht im Register | `None` | `None` |
| Keine Verbindung, Zeitlimit, HTTP-Fehler | `RegisterError`, reason `"unavailable"` | `RegisterError::Unavailable` |
| Das Register lehnt die Frage ab | `RegisterError`, reason `"refused"` | `RegisterError::Refused` |
| Die Schnittstelle hat sich geändert | `RegisterError`, reason `"changed"` | `RegisterError::Changed` |
| Es kamen weniger Einträge, als passen | `RegisterError`, reason `"incomplete"` | `RegisterError::Incomplete` |

„Nicht registriert“ kann mehrere Gründe haben: einen Tippfehler, einen Hersteller, der das
Zertifikat nicht registriert hat, oder ein ungültiges Zertifikat, dessen Nummer der Betreiber
[zurückgesetzt](https://www.zerez.net/eula) hat (Nr. 6.2). Fragen Sie den Hersteller.

zerez stellt immer nur eine Anfrage gleichzeitig, mit bis zu 100 Nummern, und wiederholt keine von
selbst. Es speichert nichts: Heben Sie auf, was Sie noch brauchen. Gesendet werden nur die Nummern oder
Wörter, nach denen Sie fragen.

## Eigener HTTP-Client oder asynchron

Frage und Antwort gehen auch ohne den Client von zerez. Senden Sie den Text als `POST` mit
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

`all` gibt die Einträge, oder einen Fehler, wenn das Register welche ausgelassen hat. `entries` ist
das, was kam; für eine Suche reicht das.

In Rust ist das das Feature `register`, mit `register::Query` und `Answer::read`. Es braucht einen
Allokator, aber weder `std` noch TLS.

Der Server handelt TLS 1.2 neu aus. Clients auf Basis von rustls können das nicht, und die Verbindung
bricht ab. Nehmen Sie einen mit dem TLS des Systems.
