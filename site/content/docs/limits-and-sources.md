+++
title = "Limits and sources"
description = "What zerez does not decide, how it is tested, and the texts it follows."
weight = 70
updated = 2026-12-28
[extra]
h1 = "What zerez does not decide, and its sources"
seo = "Sources and limits: NELEV, guides, tests"
+++

## What zerez does not decide

- **Not legal advice.** The regulation, the register and the grid operator decide.
- **Not the register.** [The lookup](@/docs/register.md) shows what the register said at that moment,
  through an interface that is not documented and can change. Everything else works without a
  network, clock or file.
- **Not the unit.** Whether a certificate describes the unit you install, and which rule and
  edition it was issued under, is for you to compare.
- **Not the certifier.** Only an accredited body may issue a certificate that counts. zerez takes
  the status from the register and does not check the accreditation.
- **Existing plants.** Plants in operation by the end of 2020 can be exempt under § 118(25)
  EnWG, and plants connected before 1 July 2017 are only partly covered. zerez judges the plant
  you describe as a new one.
- **No deadlines.** § 6 on notices and disconnection is not part of it.
- **No plant certificate with a condition.** It could be issued until 31 December 2025 only (§ 2(2b)).
- **Prototypes** follow the technical rules (§ 2(2a) s. 3, (4) s. 4).

## Edition

The rules follow NELEV as amended in May 2024 (BGBl. 2024 I Nr. 158), the current text on 28
December 2026. The constant `NELEV_EDITION` names it, to store next to an answer.

## Editions of the technical rules

zerez shows the edition a certificate was issued under and does not judge it. As of 28 December 2026:

- **VDE-AR-N 4105:2026-03** replaces 4105:2018-11. Certificates under the edition of 2018 stay
  sufficient until 12 months after the revised test standard DIN VDE V 0124-100 is in force, and at
  the latest until 24 months after the new rule is: [VDE
  FNN](https://www.vde.com/de/fnn/themen/tar/tar-niederspannung/erzeugungsanlagen-am-niederspannungsnetz-vde-ar-n-4105-2018)
  counts from March 2026. Until then, "usable" can be right for them; later it is not enough.
- **VDE-AR-N 4110:2027-01**, the medium-voltage rules, is in force from
  [1 January 2027](https://www.vde.com/de/fnn/aktuelles/veroeffentlichung-vde-ar-n-4110).

## Sources

| Rule | Source |
|---|---|
| Documents, limits, validity | [NELEV](https://www.gesetze-im-internet.de/nelev/BJNR165100017.html), §§ 2, 4, 5, 6 |
| Requirements beside the proof | [EAAV](https://www.gesetze-im-internet.de/eaav/BJNR09F0A0024.html), §§ 2, 3 |
| Plant types | [Regulation (EU) 2016/631](https://eur-lex.europa.eu/eli/reg/2016/631/oj), Article 5(2) |
| 135 kW, 36 MW, 45 MW, cos φ 0.9 | Bundesnetzagentur, decision [BK6-16-166](https://www.vde.com/resource/blob/1713598/45b58dc82856ca76b1ceea2c7e5d6ab4/auszug-bk6i-beschluss-data.pdf) |
| Total installed power | Reasoning of the regulation, [BR-Drs. 456/23](https://dserver.bundestag.de/brd/2023/0456-23.pdf), p. 8 and 10 |
| Three plants per connection point | Guide of VDE FNN, chapter 7 |
| Type B plants only | Guides of [VDE FNN](https://www.vde.com/resource/blob/2306364/ae50ed2dfe20e6584fad16e2525565e2/nelev-hinweis-download-data.pdf) and [BDEW](https://www.bdew.de/media/original_images/2024/05/22/21052024-bdew-awh-nelev-andvo-final.pdf) |
| Low voltage, up to 500 kW | [VDE-AR-N 4105:2026-03](https://www.dke.de/de/normen-standards/dokument?id=7235565&type=dke%7Cdokument), summary and list of changes at DKE |
| Every voltage | Reasoning of the regulation, BR-Drs. 456/23, p. 8 |
| Existing plants | [§ 118(25) EnWG](https://www.gesetze-im-internet.de/enwg_2005/__118.html) |
| Numbers and statuses | [ZEREZ FAQ](https://www.zerez.net/faq) and [user manual](https://shop.wind-fgw.de/wp-content/uploads/2026/03/ZEREZ-Benutzerhandbuch_Rev-5_DEU.pdf) of FGW |
| Use of the register, numbers that were reset | [Terms of use](https://www.zerez.net/eula) of ZEREZ, no. 1.2, 2.1 and 6.2 |
| Kinds of document | List of grid connection values, no. 1.12, at [zerez.net](https://www.zerez.net/otherdocuments) |

The technical rules (VDE-AR-N 4105, 4110, 4120) are paid texts. zerez names them and never
copies them.

## How it is tested

Rust and Python run the same cases: both sides of every limit, the worked examples of the VDE FNN
guide and recorded answers of the real register. Generated input checks that nothing crashes and
that more power never needs less proof.

Found a wrong answer? Please [open an issue](https://github.com/hupe1980/zerez/issues) with the
input and the paragraph.
