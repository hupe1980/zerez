+++
title = "NELEV and ZEREZ explained"
description = "What NELEV and the ZEREZ register are, who has to do what since 1 February 2025, and what the German terms mean in English."
weight = 15
updated = 2026-12-28
[extra]
seo = "What are NELEV and ZEREZ? Duties, dates and terms"
+++

**NELEV** is the German regulation that says which documents prove that a generating plant or a
battery may be connected to the grid. **ZEREZ** is the public register of the certificates used for
that proof. Since 1 February 2025 its numbers are a required part of the connection procedure.

## Why there is a proof at all

Inverters, generators and batteries have to behave in a way that keeps the grid stable, for example
when the voltage drops. The technical rules (VDE-AR-N 4105, 4110, 4120 and others) say how. Nobody
can test this on a roof, so accredited bodies test the product once and certify it. NELEV, in full
"Elektrotechnische-Eigenschaften-Nachweis-Verordnung", decides when those product certificates are
enough and when the whole plant needs a certificate of its own.

That difference matters: a plant certificate means a certification body, a project of its own, and
time. The amendment of May 2024 spared many plants up to 500 kW from it.

## From the product to the grid

1. The manufacturer has the inverter certified and registers the certificate. It gets a number such
   as `ZE-R018-RV36`; each unit it covers has four more digits.
2. The planner finds out [which proof the plant needs](@/docs/which-proof.md).
3. The operator of the plant gives the numbers to the grid operator.
4. The grid operator reads the entry: [kind, status and dates](@/docs/certificate-status.md).

zerez answers step 2 offline, and [looks up](@/docs/register.md) and judges what step 4 needs.

## Who has to do what

| Who | Duty | Since | Source |
|---|---|---|---|
| Manufacturers | Register their unit and component certificates | 1 February 2025 | NELEV §&nbsp;4(3), §&nbsp;7(4) |
| Plant operators | Give the register's number to the grid operator | 1 February 2025 | NELEV §&nbsp;4(9), §&nbsp;7(4) |
| Grid operators | Use that number | 1 February 2025 | NELEV §&nbsp;4(10) s. 1, §&nbsp;7(4) |
| Grid operators | Not ask for the certificate's content in any other way | | NELEV §&nbsp;4(10) s. 2 |
| Grid operators | Enter the number in the Marktstammdatenregister, for units commissioned since 1 January 2026, except plug-in solar | from 1 April 2027 | [pv magazine](https://www.pv-magazine.de/2026/10/23/zerez-ids-werden-ab-april-2027-pflichtangabe-im-marktstammdatenregister/) |

Whoever uses the register may rely on what it says, unless they know better or should
(NELEV § 4(8)).

## What ZEREZ is

The "Zentrale Register für Einheiten- und Komponentenzertifikate" rests on § 49d of the energy act
(EnWG). FGW e.V. runs it on behalf of the federal ministry for economic affairs. Everyone can search
it at [zerez.net](https://www.zerez.net/).

The number is often called **ZEREZ ID**; the regulation says "Registrierungsnummer". It names an
entry in the register. It does not say that the certificate is valid, or that it fits your plant.

## Terms

| German | English in zerez | Meaning |
|---|---|---|
| Einheitenzertifikat | unit certificate | Certificate for an inverter, generator or storage unit |
| Komponentenzertifikat | component certificate | Certificate for a part such as a protection device or plant controller |
| Anlagenzertifikat | plant certificate | Certificate for the whole plant as planned |
| Konformitätserklärung | declaration of conformity | States that the plant was built as certified |
| Prüfprotokoll für den Entkupplungsschutz | test record of the decoupling protection | Shows that the device that separates the plant from a faulty grid was installed and set up correctly |
| Netzverknüpfungspunkt | connection point | Where the plant meets the public grid |
| vereinbarte Einspeiseleistung | agreed feed-in | The most the plant may feed in, as agreed with the grid operator |
| installierte Leistung | installed power | AC active power of everything behind the connection point |
| Synchrone Erzeugungsanlage | synchronous plant | Generators that run in step with the grid, without an inverter |

## Is zerez the register?

No. zerez is an independent, open source library and command. The register is ZEREZ at zerez.net. The
sources behind every rule are in [Limits and sources](@/docs/limits-and-sources.md).
