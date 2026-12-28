+++
title = "Schnellstart"
description = "In fünf Minuten wissen, welchen Nachweis eine Anlage nach NELEV braucht: auf der Kommandozeile, in Python oder in Rust."
slug = "schnellstart"
weight = 10
updated = 2026-12-28
[extra]
h1 = "Schnellstart mit zerez"
seo = "Schnellstart: zerez für Kommandozeile, Python und Rust"
+++

zerez braucht fünf Angaben zum Netzverknüpfungspunkt und nennt dafür die Dokumente und den
Paragrafen. Neu im Thema? Lesen Sie zuerst [NELEV und ZEREZ einfach erklärt](@/docs/background.de.md).

## Beschreiben, was angeschlossen ist

| Feld | Bedeutung |
|---|---|
| `synchronous` | Synchrongeneratoren direkt am Netz: viele Anlagen mit Kraft-Wärme-Kopplung, Biogas und Wasserkraft |
| `non_synchronous` | alle anderen Erzeuger: Solar, Wind, alles hinter einem Wechselrichter |
| `storage` | Batteriespeicher |
| `feed_in` | die höchste Einspeisung, die mit dem Netzbetreiber vereinbart ist |
| `voltage` | `low` (Niederspannung), `medium` (unter 110 kV) oder `high` (ab 110 kV) |

Jede Leistung ist AC-Wirkleistung in Kilowatt, **geplant und schon vorhanden**. Was es nicht gibt,
ist 0. [Was Sie eingeben](@/docs/what-to-enter.de.md) erklärt die Fälle, die oft schiefgehen.

## Ohne Programmieren

Mit [uv](https://docs.astral.sh/uv/) müssen Sie nichts installieren:

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 250 --storage 0 --feed-in 250 --voltage low
```

Mehr dazu unter [Kommandozeile](@/docs/command.de.md). zerez antwortet auf Englisch und nennt die
amtlichen deutschen Namen der Dokumente.

## Python

Python 3.11 oder neuer. Es gibt fertige Pakete für Linux, macOS und Windows, ohne Abhängigkeiten.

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

`str(proof)` ist die ganze Antwort als ein Satz.

`zerez-client` ist ein anderes Projekt, dessen Python-Modul auch `zerez` heißt. Nutzen Sie die beiden in
getrennten Umgebungen.

## Rust

Rust 1.85 oder neuer. Die Crate braucht weder `std` noch einen Allokator.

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
