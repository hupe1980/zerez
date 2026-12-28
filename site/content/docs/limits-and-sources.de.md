+++
title = "Grenzen und Quellen"
description = "Was zerez nicht entscheidet, wie es getestet ist und welchen Texten es folgt."
slug = "grenzen-und-quellen"
weight = 70
updated = 2026-12-28
[extra]
h1 = "Was zerez nicht entscheidet, und die Quellen"
seo = "Quellen und Grenzen: NELEV, Leitfäden, Tests"
+++

## Was zerez nicht entscheidet

- **Keine Rechtsberatung.** Es entscheiden die Verordnung, das Register und der Netzbetreiber.
- **Nicht das Register.** [Die Abfrage](@/docs/register.de.md) zeigt, was das Register in diesem Moment
  sagte, über eine Schnittstelle, die nicht dokumentiert ist und sich ändern kann. Alles andere arbeitet
  ohne Netzwerk, Uhr und Dateien.
- **Nicht die Einheit.** Ob ein Zertifikat die Einheit beschreibt, die Sie einbauen, und nach welcher
  Regel und Ausgabe es ausgestellt ist, vergleichen Sie selbst.
- **Nicht die Zertifizierungsstelle.** Nur eine akkreditierte Stelle darf ein Zertifikat ausstellen,
  das zählt. zerez übernimmt den Status aus dem Register und prüft die Akkreditierung nicht.
- **Bestandsanlagen.** Anlagen, die bis Ende 2020 in Betrieb waren, können nach § 118 Abs. 25 EnWG
  ausgenommen sein; für Anlagen mit Anschluss vor dem 1. Juli 2017 gilt die Verordnung nur teilweise.
  zerez beurteilt die beschriebene Anlage als neue.
- **Keine Fristen.** § 6 über Mitteilungen und Trennung vom Netz gehört nicht dazu.
- **Kein Anlagenzertifikat unter Auflagen.** Es durfte nur bis 31. Dezember 2025 ausgestellt werden
  (§ 2 Abs. 2b).
- **Prototypen** folgen den technischen Regeln (§ 2 Abs. 2a S. 3, Abs. 4 S. 4).

## Ausgabe

Die Regeln folgen der NELEV in der Fassung vom Mai 2024 (BGBl. 2024 I Nr. 158), dem geltenden Text am
28. Dezember 2026. Die Konstante `NELEV_EDITION` nennt sie, damit Sie sie neben einer Antwort
    speichern können.

## Ausgaben der technischen Regeln

zerez zeigt, nach welcher Ausgabe ein Zertifikat ausgestellt ist, und bewertet sie nicht. Stand 28.
Dezember 2026:

- **VDE-AR-N 4105:2026-03** löst 4105:2018-11 ab. Zertifikate nach der Ausgabe von 2018 genügen
  noch, bis die überarbeitete Prüfnorm DIN VDE V 0124-100 zwölf Monate in Kraft ist, längstens aber
  bis 24 Monate nach Inkrafttreten der neuen Regel: Der [VDE
  FNN](https://www.vde.com/de/fnn/themen/tar/tar-niederspannung/erzeugungsanlagen-am-niederspannungsnetz-vde-ar-n-4105-2018)
  rechnet ab März 2026. So lange kann „verwendbar“ für sie stimmen; danach reicht es nicht mehr.
- **VDE-AR-N 4110:2027-01**, die Regel für die Mittelspannung, gilt ab dem
  [1. Januar 2027](https://www.vde.com/de/fnn/aktuelles/veroeffentlichung-vde-ar-n-4110).

## Quellen

| Regel | Quelle |
|---|---|
| Dokumente, Grenzen, Gültigkeit | [NELEV](https://www.gesetze-im-internet.de/nelev/BJNR165100017.html), §§ 2, 4, 5, 6 |
| Anforderungen neben dem Nachweis | [EAAV](https://www.gesetze-im-internet.de/eaav/BJNR09F0A0024.html), §§ 2, 3 |
| Anlagentypen | [Verordnung (EU) 2016/631](https://eur-lex.europa.eu/eli/reg/2016/631/oj), Artikel 5 Abs. 2 |
| 135 kW, 36 MW, 45 MW, cos φ 0,9 | Bundesnetzagentur, Beschluss [BK6-16-166](https://www.vde.com/resource/blob/1713598/45b58dc82856ca76b1ceea2c7e5d6ab4/auszug-bk6i-beschluss-data.pdf) |
| Gesamte installierte Leistung | Begründung der Verordnung, [BR-Drs. 456/23](https://dserver.bundestag.de/brd/2023/0456-23.pdf), S. 8 und 10 |
| Drei Anlagen je Netzverknüpfungspunkt | Leitfaden des VDE FNN, Kapitel 7 |
| Nur Anlagen vom Typ B | Leitfäden von [VDE FNN](https://www.vde.com/resource/blob/2306364/ae50ed2dfe20e6584fad16e2525565e2/nelev-hinweis-download-data.pdf) und [BDEW](https://www.bdew.de/media/original_images/2024/05/22/21052024-bdew-awh-nelev-andvo-final.pdf) |
| Niederspannung bis 500 kW | [VDE-AR-N 4105:2026-03](https://www.dke.de/de/normen-standards/dokument?id=7235565&type=dke%7Cdokument), Zusammenfassung und Änderungsliste bei der DKE |
| Jede Spannungsebene | Begründung der Verordnung, BR-Drs. 456/23, S. 8 |
| Bestandsanlagen | [§ 118 Abs. 25 EnWG](https://www.gesetze-im-internet.de/enwg_2005/__118.html) |
| Nummern und Status | [ZEREZ-FAQ](https://www.zerez.net/faq) und [Benutzerhandbuch](https://shop.wind-fgw.de/wp-content/uploads/2026/03/ZEREZ-Benutzerhandbuch_Rev-5_DEU.pdf) des FGW |
| Nutzung des Registers, zurückgesetzte Nummern | [Nutzungsbedingungen](https://www.zerez.net/eula) von ZEREZ, Nr. 1.2, 2.1 und 6.2 |
| Arten von Dokumenten | Liste der Netzanschlusswerte, Nr. 1.12, auf [zerez.net](https://www.zerez.net/otherdocuments) |

Die technischen Regeln (VDE-AR-N 4105, 4110, 4120) sind kostenpflichtig. zerez nennt sie und gibt
sie nie wieder.

## Wie es getestet ist

Rust und Python prüfen dieselben Fälle: beide Seiten jeder Grenze, die durchgerechneten Beispiele
aus dem Leitfaden des VDE FNN und aufgezeichnete Antworten des echten Registers. Erzeugte Eingaben
prüfen, dass nichts abstürzt und mehr Leistung nie weniger Nachweis braucht.

Eine falsche Antwort gefunden? Bitte [melden Sie sie](https://github.com/hupe1980/zerez/issues) mit
Eingabe und Paragraf.
