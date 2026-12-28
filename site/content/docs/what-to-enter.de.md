+++
title = "Was Sie eingeben"
description = "AC-Leistung oder Modulleistung, Erweiterungen, Batterien, vorhandene Anlagen, begrenzte Einspeisung: was in welches Feld gehört."
slug = "was-sie-eingeben"
weight = 30
updated = 2026-12-28
[extra]
h1 = "Was zählt als installierte Leistung und Einspeisung?"
seo = "AC-Leistung, kWp, Speicher: was nach § 2 NELEV zählt"
+++

Geben Sie AC-Wirkleistung in kW ein, für alles, was hinter dem Netzverknüpfungspunkt stehen wird, neu
und vorhanden. Die meisten falschen Antworten kommen von einem der folgenden Fehler.

## Eine Erweiterung ist keine neue Anlage

Geben Sie ein, was geplant ist, **und was schon da ist**. Eine Solaranlage mit 134 kW, die 116 kW
dazubekommt, ist eine Anlage mit 250 kW, also Typ B:

```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0, non_synchronous=134 + 116, storage=0, feed_in=250, voltage="medium"
)
print(point.plant_type("non_synchronous"), point.proof("non_synchronous").citation)
# B NELEV § 2(4) s. 1
```

Auch alte Anlagen, die selbst kein neues Zertifikat brauchen, zählen in der Summe mit
(§ 2 Abs. 5 S. 2 Nr. 2).

## AC-Leistung, nicht kWp

Geben Sie die Wirkleistung auf der AC-Seite ein, bei Solar die des Wechselrichters. Die
Modulleistung (kWp) zählt nicht, eine Batterie auf der DC-Seite desselben Wechselrichters auch
nicht. Der Wert steht im Einheitenzertifikat (*P*<sub>Emax</sub>).

Ist ein Wechselrichter dauerhaft begrenzt und mit einem Passwort geschützt, zählt die verringerte
Leistung. Weniger Module allein verringern sie nicht.

Haben Sie nur die Scheinleistung in kVA: Die deutschen Grenzen rechnen mit cos φ = 0,9. 150 kVA sind
also 135 kW.

## Welches Feld

| Feld | Was hineingehört |
|---|---|
| `synchronous` | Generatoren, die ohne Wechselrichter im Takt des Netzes laufen: viele Anlagen mit Kraft-Wärme-Kopplung, Biogas und Wasserkraft |
| `non_synchronous` | Solar, Wind, Brennstoffzellen, Asynchrongeneratoren, alles hinter einem Wechselrichter |
| `storage` | Batterien mit eigenem Wechselrichter auf der AC-Seite, auch wenn sie nie ins öffentliche Netz einspeisen |

Synchrongeneratoren bilden nur dann eine Anlage, wenn sie sich einen Regler oder einen Transformator
teilen. Tun Ihre das nicht, nennt zerez vielleicht einen höheren Typ als nötig, nie einen niedrigeren.

## `feed_in`: was vereinbart ist

Die höchste Wirkleistung, die an diesem Punkt ins Netz fließen darf, vereinbart mit dem Netzbetreiber.
Sie kann kleiner sein als die installierte Leistung, etwa wenn ein Regler sie begrenzt, und sie kann
null sein.

## `voltage`: am Netzverknüpfungspunkt

| Wert | Spannung |
|---|---|
| `low` | bis 1 kV |
| `medium` | über 1 kV und unter 110 kV |
| `high` | ab 110 kV |

Ein Anschluss mit 60 kV ist hier `medium`: Die Regel kennt keine andere Grenze.

## Genaue Zahlen

270 kW und 500 kW sind Grenzen, deshalb ist die Leistung auf das Milliwatt genau. zerez nimmt ganze
Zahlen und Dezimalzahlen als Text mit Punkt. `float`, ein Komma und mehr als sechs Nachkommastellen
weist es ab:

```python
from zerez import ConnectionPoint, ZerezError

try:
    ConnectionPoint(
        synchronous=0, non_synchronous=270, storage=130, feed_in="269,9", voltage="medium"
    )
except ZerezError as error:
    message = str(error)

print(message)
# feed_in: character 4: write the decimals after a point, not a comma
```
