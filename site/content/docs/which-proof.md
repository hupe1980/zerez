+++
title = "Which proof"
description = "When does a plant in Germany need a plant certificate (Anlagenzertifikat)? The rule of NELEV § 2 in tables, from 135 kW, with limits and conditions."
weight = 20
updated = 2026-12-28
[extra]
h1 = "Which proof does a plant need under NELEV?"
seo = "Plant certificate needed? The 270 and 500 kW rule"
+++

A plant of type B or C, from 135 kW, needs a plant certificate (Anlagenzertifikat) unless its agreed
feed-in is at most 270 kW **and** the installed power behind the connection point is at most 270 kW,
or at most 500 kW from medium voltage upwards. Then certificates of the units and components are
enough. Smaller plants need no plant certificate.

## First, the plant type

Behind one connection point there can be up to three plants: all **synchronous** generators
together, all **other** generation together, and all **storage** together. Each has its own type,
from its installed power and the voltage. The lower limit belongs to the type.

| Type | Below 110 kV | 110 kV and above |
|---|---|---|
| none | below 0.8 kW | |
| A | from 0.8 kW | |
| B | from 135 kW | |
| C | from 36 MW | |
| D | from 45 MW | any power |

Below 0.8 kW and below 110 kV there is no type, and zerez refuses the plant. The technical rules
still apply to it.

## Then, the proof

| Type | Installed, all plants | Feed-in | Voltage | Documents | NELEV |
|---|---|---|---|---|---|
| A | | | | What the technical rules ask for | § 2(1) |
| B | up to 270 kW | up to 270 kW | any below 110 kV | Unit and component certificates | § 2(4) s. 1 |
| B | over 270 to 500 kW | up to 270 kW | medium | The same, and a test record of the decoupling protection | § 2(4) s. 2 |
| B | otherwise | | | Plant certificate and declaration of conformity | § 2(2), (2a) |
| C | | | | The same as the row above, and checked simulation models | § 2(2), (2a), (3) |
| D | | | | Checked simulation models, and what the technical rules ask for | § 2(1), (3) |

For type A and D, § 2(2) to (2b) do not name the documents of the plant itself. zerez says so and
does not invent any.

## The condition of the simpler proof

The first two rows of type B are an exemption. It holds only if the units and components have
valid certificates **issued under the low-voltage rules** (VDE-AR-N 4105), at medium voltage
too. Without them, the plant certificate is needed. The operator may also choose the plant
certificate freely (§ 2(4) s. 3).

For units from 135 kW that have no certificate under VDE-AR-N 4105:2018, VDE FNN also accepts one
under VDE-AR-N 4110:2023, [for a time of
transition](https://www.vde.com/de/fnn/themen/tar/tar-niederspannung/erzeugungsanlagen-am-niederspannungsnetz-vde-ar-n-4105-2018).
The regulation does not say so: ask the grid operator.

## What the EAAV adds

§ 2(1) also asks for proof of the requirements in § 3 of the
[EAAV](https://www.gesetze-im-internet.de/eaav/BJNR09F0A0024.html), the regulation on technical
requirements of 2024. They apply from medium voltage upwards, if feed-in is at most 270 kW and 135
to 500 kW are installed in all, and they bind **every** plant behind the point, also one of type A:

| Installed, all plants | What applies beside the low-voltage rules | EAAV |
|---|---|---|
| 135 to 270 kW | Frequency settings of the medium-voltage rules; island detection off | § 3(1) |
| over 270 to 500 kW | The same, and a decoupling protection for the whole point | § 3(1), (2) |
| the same, feed-in below 54 % of it | The same, and monitoring of the feed-in under the medium-voltage rules | § 3(1), (2) |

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

In the third row `kind` is `settings_protection_and_monitoring` (§ 3(2) s. 1 no. 2). With 500 kW
installed and 270 kW of feed-in you are just outside it: 270 is 54 % of 500. Storage counts here too,
as in the guide of VDE FNN.

## How far from the simpler proof?

If a type B plant needs a plant certificate, the answer says by how much the connection point is
over the limits:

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

A lower agreed feed-in or a smaller inverter may avoid the certificate. Whether that pays is yours
to decide; a lower feed-in needs a device that monitors it. The limit for installed power is 270 kW
at low voltage and 500 kW at medium voltage.

## Where the texts disagree

In three cases another official or technical text asks for less than the regulation, as zerez reads
it. The answer stays the stricter one, `disputed` names the case, and the sentence says why. Then
ask the grid operator before you order anything.

| `disputed` | zerez | The other text |
|---|---|---|
| `type_b_only` | counts all installed power, as the reasoning of the regulation does | The guides of VDE FNN and BDEW count only plants of type B, from 135 kW each. VDE FNN still recommends the plant certificate |
| `low_voltage_rules` | ends the simpler proof at 270 kW installed at low voltage, as § 2(4) does | [VDE-AR-N 4105:2026-03](https://www.dke.de/de/normen-standards/dokument?id=7235565&type=dke%7Cdokument) asks for a plant certificate only above 500 kW |
| `high_voltage` | calls every plant from 110 kV type D, as Regulation (EU) 2016/631 does | The reasoning of the regulation and the guides allow the simpler proof at every voltage |

At low voltage § 7(1) matters too: where no recognised technical rule for the plant certificate
exists, § 2(2) does not apply.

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
