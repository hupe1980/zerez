+++
title = "Kommandozeile"
description = "Dieselben Antworten ohne Programmieren: proof, number, use, lookup und search, als Text oder JSON."
slug = "kommandozeile"
weight = 60
updated = 2026-12-28
[extra]
h1 = "Der Befehl zerez"
seo = "Der Befehl zerez: Nachweis, Nummer, Status, Abfrage"
+++

Das Python-Paket bringt einen Befehl mit. Mit [uv](https://docs.astral.sh/uv/) läuft er ohne
Installation; nach `pip install zerez` heißt er `zerez`. Er antwortet auf Englisch.

## Welcher Nachweis

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 270 --storage 130 --feed-in 270 --voltage medium
400 kW installed behind the connection point
for every plant: the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off, and a decoupling protection for the whole connection point (EAAV § 3(1), (2))

non_synchronous, type B: a test record of the decoupling protection and valid unit and component certificates, all issued under the low-voltage rules; without them, a plant certificate and a declaration of conformity (NELEV § 2(4) s. 2)
  - Einheiten- und Komponentenzertifikate
  - Prüfprotokoll für den Entkupplungsschutz

storage, type A: what the technical rules ask for (NELEV § 2(1))
```

Er antwortet für jede Anlage, die es gibt. Eine Anlage unter 0,8 kW hat keinen Typ; sie wird
genannt, und die anderen werden beantwortet.

## Ist das eine Nummer?

```console
$ uvx zerez number ze-r018-rv36-0001
ZE-R018-RV36-0001: well formed; only the register knows whether it exists
```

## Darf es verwendet werden?

Übergeben Sie Texte und Tage so, wie das Register sie zeigt:

```console
$ uvx zerez use --kind Zertifikat --status abgelaufen --valid-from 2021-03-01 --valid-until 2026-02-28 --day 2026-12-28
first connection: not usable: the certificate has expired (NELEV § 5(5) s. 2)
in operation: usable: the certificate has expired (NELEV § 5(5) s. 1)
```

Ein Zertifikat nach den Regeln für die Niederspannung hat keinen letzten Tag: `--valid-until
no_end`. Für einen Tag, den Sie nicht kennen, schreiben Sie `unknown`.

## Im Register nachschlagen

`lookup` und `search` [fragen das Register](@/docs/register.de.md); alle anderen Befehle arbeiten ohne
Netzwerk.

```console
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```

- Übergeben Sie viele Nummern auf einmal, von Einheiten oder Zertifikaten, oder `-`, um eine je Zeile zu
  lesen: `uvx zerez lookup - --day today < nummern.txt`
- `--day` ergänzt, wofür jedes an diesem Tag verwendet werden kann. `today` ist heute.
- `--csv ergebnis.csv` schreibt zusätzlich eine Tabelle, eine Zeile je Einheit, mit Ihrem Text in
  der ersten Spalte. Sie ist für ein deutsches Excel gemacht: Semikolon als Trenner, Komma vor den
  Nachkommastellen.
- Eine Zeile, die keine ZEREZ-Nummer ist, bekommt ihren Fehler; die anderen werden trotzdem beantwortet.

`search` zeigt die ersten 50 Einträge, die jedes Wort in Modell, Inhaber oder Nummer enthalten, und wie
viele es gibt: `uvx zerez search deye sun-30k`.

## Für andere Programme

`--json` gibt die Antwort als JSON aus, mit denselben Namen wie in Python; bei `lookup` und `search` ist
es eine Liste. Meldungen gehen an die Standardfehlerausgabe.

| Exit-Code | Bedeutung |
|---|---|
| 0 | beantwortet; jede Nummer wurde gefunden |
| 1 | eine Nummer ist nicht registriert, oder die Suche fand nichts |
| 2 | falsche Eingabe, oder eine der Nummern hat nicht die richtige Form |
| 3 | keine Antwort vom Register |
