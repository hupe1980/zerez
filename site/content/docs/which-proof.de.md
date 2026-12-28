+++
title = "Welcher Nachweis"
description = "Wann braucht eine Anlage ein Anlagenzertifikat? Die Regel aus § 2 NELEV in Tabellen: ab 135 kW, mit den Grenzen 270 und 500 kW und ihren Bedingungen."
slug = "welcher-nachweis"
weight = 20
updated = 2026-12-28
[extra]
h1 = "Welchen Nachweis braucht eine Anlage nach NELEV?"
seo = "Anlagenzertifikat nötig? Die 270- und 500-kW-Regel"
+++

Eine Anlage vom Typ B oder C, ab 135 kW, braucht ein Anlagenzertifikat, außer ihre vereinbarte
Einspeisung beträgt höchstens 270 kW **und** die installierte Leistung hinter dem
Netzverknüpfungspunkt höchstens 270 kW, ab Mittelspannung mit Prüfprotokoll höchstens 500 kW. Dann
genügen Einheiten- und Komponentenzertifikate. Kleinere Anlagen brauchen kein Anlagenzertifikat.

## Zuerst der Anlagentyp

Hinter einem Netzverknüpfungspunkt gibt es bis zu drei Anlagen: alle **synchronen** Generatoren
zusammen, alle **übrigen** Erzeuger zusammen und alle **Speicher** zusammen. Jede hat ihren eigenen
Typ, aus ihrer installierten Leistung und der Spannung. Die untere Grenze gehört zum Typ.

| Typ | unter 110 kV | ab 110 kV |
|---|---|---|
| keiner | unter 0,8 kW | |
| A | ab 0,8 kW | |
| B | ab 135 kW | |
| C | ab 36 MW | |
| D | ab 45 MW | jede Leistung |

Unter 0,8 kW und unter 110 kV gibt es keinen Typ, und zerez weist die Anlage ab. Die technischen
Regeln gelten für sie trotzdem.

## Dann der Nachweis

| Typ | installiert, alle Anlagen | Einspeisung | Spannung | Dokumente | NELEV |
|---|---|---|---|---|---|
| A | | | | was die technischen Regeln verlangen | § 2 Abs. 1 |
| B | bis 270 kW | bis 270 kW | jede unter 110 kV | Einheiten- und Komponentenzertifikate | § 2 Abs. 4 S. 1 |
| B | über 270 bis 500 kW | bis 270 kW | Mittelspannung | dieselben und ein Prüfprotokoll für den Entkupplungsschutz | § 2 Abs. 4 S. 2 |
| B | sonst | | | Anlagenzertifikat und Konformitätserklärung | § 2 Abs. 2, 2a |
| C | | | | wie in der Zeile darüber, dazu überprüfte Simulationsmodelle | § 2 Abs. 2, 2a, 3 |
| D | | | | überprüfte Simulationsmodelle und was die technischen Regeln verlangen | § 2 Abs. 1, 3 |

Für die Typen A und D nennt § 2 Abs. 2 bis 2b keine Dokumente der Anlage selbst. zerez sagt das und
erfindet keine.

## Die Bedingung für den einfachen Nachweis

Die ersten beiden Zeilen für Typ B sind eine Ausnahme. Sie gilt nur, wenn Einheiten und Komponenten
gültige Zertifikate **nach den Regeln für die Niederspannung** (VDE-AR-N 4105) haben, auch in der
Mittelspannung. Fehlen sie, braucht es das Anlagenzertifikat. Der Betreiber darf es auch freiwillig
wählen (§ 2 Abs. 4 S. 3).

Für Einheiten ab 135 kW ohne Zertifikat nach VDE-AR-N 4105:2018 akzeptiert der VDE FNN [für eine
Übergangszeit](https://www.vde.com/de/fnn/themen/tar/tar-niederspannung/erzeugungsanlagen-am-niederspannungsnetz-vde-ar-n-4105-2018)
auch eines nach VDE-AR-N 4110:2023. In der Verordnung steht das nicht: Fragen Sie den Netzbetreiber.

## Was die EAAV ergänzt

Nach § 2 Abs. 1 sind auch die Anforderungen aus § 3 der
[EAAV](https://www.gesetze-im-internet.de/eaav/BJNR09F0A0024.html) nachzuweisen, der
Energieanlagen-Anforderungen-Verordnung von 2024. Sie gelten ab Mittelspannung, wenn die Einspeisung
höchstens 270 kW beträgt und insgesamt 135 bis 500 kW installiert sind, und zwar für **jede** Anlage
hinter dem Punkt, auch für eine vom Typ A:

| installiert, alle Anlagen | was neben den Regeln für die Niederspannung gilt | EAAV |
|---|---|---|
| 135 bis 270 kW | Frequenzeinstellungen nach den Regeln für die Mittelspannung; Inselnetzerkennung aus | § 3 Abs. 1 |
| über 270 bis 500 kW | dasselbe und ein übergeordneter Entkupplungsschutz | § 3 Abs. 1, 2 |
| ebenso, Einspeisung unter 54 % davon | dasselbe und eine Überwachung der Einspeisung nach den Regeln für die Mittelspannung | § 3 Abs. 1, 2 |

```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0, non_synchronous=130, storage=150, feed_in=270, voltage="medium"
)
print(point.proof("non_synchronous").kind)
# technical_rules
print(point.eaav.kind, point.eaav.citation)
# settings_and_protection EAAV § 3(1), (2)
```

In der dritten Zeile heißt `kind` `settings_protection_and_monitoring` (§ 3 Abs. 2 S. 1 Nr. 2). Bei
500 kW installierter Leistung und 270 kW Einspeisung gilt sie gerade noch nicht: 270 sind 54 % von 500.
Speicher zählen hier mit, wie im Hinweis des VDE FNN.

## Wie weit ist es bis zum einfachen Nachweis?

Braucht eine Anlage vom Typ B ein Anlagenzertifikat, sagt die Antwort, um wie viel der
Netzverknüpfungspunkt über den Grenzen liegt:

```python
from zerez import ConnectionPoint

proof = ConnectionPoint(
    synchronous=70, non_synchronous=400, storage=130, feed_in=300, voltage="medium"
).proof("non_synchronous")

print(proof.kind)
# plant_certificate
print(proof.excess.feed_in, proof.excess.installed)
# 30 100
```

Eine niedrigere vereinbarte Einspeisung oder ein kleinerer Wechselrichter kann das Zertifikat
ersparen. Ob sich das lohnt, entscheiden Sie; eine niedrigere Einspeisung braucht ein Gerät, das sie
überwacht. Die Grenze der installierten Leistung ist 270 kW in der
Niederspannung und 500 kW in der Mittelspannung.

## Wo die Texte sich widersprechen

In drei Fällen verlangt ein anderer amtlicher oder technischer Text weniger als die Verordnung, so
wie zerez sie liest. Die Antwort bleibt die strengere, `disputed` nennt den Fall, und der Satz sagt,
warum. Fragen Sie dann den Netzbetreiber, bevor Sie etwas bestellen.

| `disputed` | zerez | der andere Text |
|---|---|---|
| `type_b_only` | zählt die gesamte installierte Leistung, wie die Begründung der Verordnung | Die Leitfäden von VDE FNN und BDEW zählen nur Anlagen vom Typ B, ab je 135 kW. Der VDE FNN empfiehlt das Anlagenzertifikat trotzdem |
| `low_voltage_rules` | beendet den einfachen Nachweis in der Niederspannung bei 270 kW installierter Leistung, wie § 2 Abs. 4 | [VDE-AR-N 4105:2026-03](https://www.dke.de/de/normen-standards/dokument?id=7235565&type=dke%7Cdokument) verlangt ein Anlagenzertifikat erst über 500 kW |
| `high_voltage` | ordnet ab 110 kV jede Anlage dem Typ D zu, wie die Verordnung (EU) 2016/631 | Die Begründung der Verordnung und die Leitfäden lassen den einfachen Nachweis in jeder Spannungsebene zu |

In der Niederspannung zählt auch § 7 Abs. 1: Wo es für das Anlagenzertifikat keine allgemein
anerkannten Regeln der Technik gibt, ist § 2 Abs. 2 nicht anzuwenden.

```python
from zerez import ConnectionPoint

# Figure 7 of the VDE FNN guide: 600 kW in all, but only 400 kW of type B.
point = ConnectionPoint(
    synchronous=100, non_synchronous=400, storage=100, feed_in=270, voltage="medium"
)
proof = point.proof("non_synchronous")

print(proof.kind, proof.disputed)
# plant_certificate type_b_only
```
