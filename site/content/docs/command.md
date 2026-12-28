+++
title = "Command line"
description = "The same answers without code: proof, number, use, lookup and search, as text or JSON."
weight = 60
updated = 2026-12-28
[extra]
h1 = "The zerez command"
seo = "zerez command: proof, number, status and lookup"
+++

The Python package has a command. With [uv](https://docs.astral.sh/uv/) it runs without
installing; after `pip install zerez` it is `zerez`.

## Which proof

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 270 --storage 130 --feed-in 270 --voltage medium
400 kW installed behind the connection point
for every plant: the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off, and a decoupling protection for the whole connection point (EAAV § 3(1), (2))

non_synchronous, type B: a test record of the decoupling protection and valid unit and component certificates, all issued under the low-voltage rules; without them, a plant certificate and a declaration of conformity (NELEV § 2(4) s. 2)
  - Einheiten- und Komponentenzertifikate
  - Prüfprotokoll für den Entkupplungsschutz

storage, type A: what the technical rules ask for (NELEV § 2(1))
```

It answers for every plant that is there. A plant below 0.8 kW has no type; it is named, and the
others are answered.

## Is it a number?

```console
$ uvx zerez number ze-r018-rv36-0001
ZE-R018-RV36-0001: well formed; only the register knows whether it exists
```

## May it be used?

Pass the texts and days as the register shows them:

```console
$ uvx zerez use --kind Zertifikat --status abgelaufen --valid-from 2021-03-01 --valid-until 2026-02-28 --day 2026-12-28
first connection: not usable: the certificate has expired (NELEV § 5(5) s. 2)
in operation: usable: the certificate has expired (NELEV § 5(5) s. 1)
```

A certificate under the low-voltage rules has no last day: `--valid-until no_end`. For a day you do
not know, write `unknown`.

## Look it up

`lookup` and `search` [ask the register](@/docs/register.md); all other commands work offline.

```console
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```

- Give many numbers at once, of units or certificates, or `-` to read one from each line:
  `uvx zerez lookup - --day today < numbers.txt`
- `--day` adds what each can be used for on that day, or `today`.
- `--csv result.csv` also writes a table for a spreadsheet, one row for each unit, with your own
  text in the first column. It is made for a German Excel: semicolons, and a comma before the
  decimals.
- A line that is not a ZEREZ number gets its error; the others are answered all the same.

`search` shows the first 50 entries that have every word in the model, the holder or a number, and
how many there are: `uvx zerez search deye sun-30k`.

## For other programs

`--json` prints the answer as JSON, with the same names as in Python; for `lookup` and `search` it is
a list. Messages go to standard error.

| Exit code | Meaning |
|---|---|
| 0 | Answered; every number was found |
| 1 | A number is not registered, or the search found nothing |
| 2 | Bad input, or one of the numbers is not well formed |
| 3 | No answer from the register |
