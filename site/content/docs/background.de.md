+++
title = "NELEV und ZEREZ einfach erklärt"
description = "Was die NELEV und das Register ZEREZ sind, wer seit dem 1. Februar 2025 was tun muss, und was die Fachbegriffe bedeuten."
slug = "nelev-und-zerez"
weight = 15
updated = 2026-12-28
[extra]
seo = "Was sind NELEV und ZEREZ? Pflichten, Fristen, Begriffe"
+++

Die **NELEV** regelt, mit welchen Dokumenten der Betreiber einer Erzeugungsanlage oder eines
Speichers nachweist, dass die Anlage ans Netz darf. **ZEREZ** ist das öffentliche Register der
Zertifikate, die dafür gebraucht werden. Seit dem 1. Februar 2025 sind seine Nummern im Verfahren
für den Netzanschluss Pflicht.

## Warum es einen Nachweis gibt

Wechselrichter, Generatoren und Speicher müssen sich so verhalten, dass das Netz stabil bleibt, zum
Beispiel wenn die Spannung einbricht. Wie, steht in den technischen Regeln (VDE-AR-N 4105, 4110, 4120
und weiteren). Auf dem Dach lässt sich das nicht prüfen. Deshalb prüfen akkreditierte Stellen das
Produkt einmal und stellen ein Zertifikat aus. Die NELEV, ausgeschrieben
„Elektrotechnische-Eigenschaften-Nachweis-Verordnung“, legt fest, wann diese Zertifikate reichen und
wann die ganze Anlage ein eigenes braucht.

Der Unterschied ist groß: Ein Anlagenzertifikat bedeutet eine Zertifizierungsstelle, ein eigenes
Projekt und Zeit. Seit der Änderung vom Mai 2024 brauchen viele Anlagen bis 500 kW keines mehr.

## Vom Produkt zum Netzanschluss

1. Der Hersteller lässt den Wechselrichter zertifizieren und registriert das Zertifikat. Es erhält
   eine Nummer wie `ZE-R018-RV36`, jede Einheit darin vier weitere Ziffern.
2. Der Planer klärt, [welchen Nachweis die Anlage braucht](@/docs/which-proof.de.md).
3. Der Betreiber der Anlage gibt die Nummern an den Netzbetreiber.
4. Der Netzbetreiber liest den Eintrag: [Art, Status und Daten](@/docs/certificate-status.de.md).

zerez beantwortet Schritt 2 ohne Netzwerk. Was Schritt 4 braucht, [fragt es ab](@/docs/register.de.md)
und bewertet es.

## Wer was tun muss

| Wer | Pflicht | Seit | Quelle |
|---|---|---|---|
| Hersteller | Einheiten- und Komponentenzertifikate registrieren | 1. Februar 2025 | NELEV §&nbsp;4 Abs. 3, §&nbsp;7 Abs. 4 |
| Anlagenbetreiber | die Registrierungsnummer an den Netzbetreiber übermitteln | 1. Februar 2025 | NELEV §&nbsp;4 Abs. 9, §&nbsp;7 Abs. 4 |
| Netzbetreiber | diese Nummer verwenden | 1. Februar 2025 | NELEV §&nbsp;4 Abs. 10 S. 1, §&nbsp;7 Abs. 4 |
| Netzbetreiber | den Inhalt des Zertifikats nicht auf anderem Weg verlangen | | NELEV §&nbsp;4 Abs. 10 S. 2 |
| Netzbetreiber | die Nummer ins Marktstammdatenregister eintragen, für Einheiten mit Inbetriebnahme seit dem 1. Januar 2026, außer Steckersolar | ab 1. April 2027 | [pv magazine](https://www.pv-magazine.de/2026/10/23/zerez-ids-werden-ab-april-2027-pflichtangabe-im-marktstammdatenregister/) |

Wer das Register nutzt, darf sich auf seinen Inhalt verlassen, solange er es nicht besser weiß oder
wissen müsste (NELEV § 4 Abs. 8).

## Was ZEREZ ist

Das „Zentrale Register für Einheiten- und Komponentenzertifikate“ beruht auf § 49d EnWG. Der FGW e.V.
betreibt es im Auftrag des Bundeswirtschaftsministeriums. Suchen kann es
jeder, unter [zerez.net](https://www.zerez.net/).

Die Nummer heißt oft **ZEREZ-ID**; die Verordnung sagt „Registrierungsnummer“. Sie bezeichnet einen
Eintrag im Register. Sie sagt nicht, dass das Zertifikat gültig ist oder zu Ihrer Anlage passt.

## Begriffe

| Deutsch | Englisch in zerez | Bedeutung |
|---|---|---|
| Einheitenzertifikat | unit certificate | Zertifikat für einen Wechselrichter, einen Generator oder ein Speichersystem |
| Komponentenzertifikat | component certificate | Zertifikat für ein Bauteil, etwa ein Schutzgerät oder einen Anlagenregler |
| Anlagenzertifikat | plant certificate | Zertifikat für die ganze Anlage, wie sie geplant ist |
| Konformitätserklärung | declaration of conformity | bestätigt, dass die Anlage gebaut wurde wie zertifiziert |
| Prüfprotokoll für den Entkupplungsschutz | test record of the decoupling protection | belegt, dass das Gerät, das die Anlage bei einer Netzstörung trennt, richtig eingebaut und eingestellt ist |
| Netzverknüpfungspunkt | connection point | hier trifft die Anlage auf das öffentliche Netz |
| vereinbarte Einspeiseleistung | agreed feed-in | so viel darf die Anlage höchstens einspeisen, vereinbart mit dem Netzbetreiber |
| installierte Leistung | installed power | AC-Wirkleistung von allem, was hinter dem Netzverknüpfungspunkt steht |
| Synchrone Erzeugungsanlage | synchronous plant | Generatoren, die ohne Wechselrichter im Takt des Netzes laufen |

## Ist zerez das Register?

Nein. zerez ist eine unabhängige, quelloffene Bibliothek mit einem Kommandozeilenprogramm. Das
Register ist ZEREZ unter zerez.net. Die Quellen zu jeder Regel stehen unter
[Grenzen und Quellen](@/docs/limits-and-sources.de.md).
