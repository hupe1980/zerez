+++
title = "What to enter"
description = "AC power or module power, extensions, batteries, plants that are already there, limited feed-in: what belongs into which field."
weight = 30
updated = 2026-12-28
[extra]
h1 = "What counts as installed power and feed-in?"
seo = "AC power, kWp, batteries: what counts for NELEV § 2"
+++

Enter AC active power in kW, for everything that will be behind the connection point, new and
existing. Most wrong answers come from one of the mistakes below.

## An extension is not a new plant

Enter everything that will be behind the connection point: what is planned **and what is already
there**. A solar plant of 134 kW that gets 116 kW more is one plant of 250 kW, and type B:

```python
from zerez import ConnectionPoint

point = ConnectionPoint(
    synchronous=0, non_synchronous=134 + 116, storage=0, feed_in=250, voltage="medium"
)
print(point.plant_type("non_synchronous"), point.proof("non_synchronous").citation)
# B NELEV § 2(4) s. 1
```

Old plants that need no new certificate themselves count in the total too (§ 2(5) s. 2 no. 2).

## AC power, not kWp

Enter the active power on the AC side: for solar, the inverter's. Module power (kWp) does not
count, nor does a battery on the DC side of the same inverter. The unit certificate states the
value (*P*<sub>Emax</sub>).

If an inverter is permanently limited, protected by a password, its reduced power counts. Fewer
modules alone do not reduce it.

If you only have the apparent power in kVA, the German limits assume cos φ = 0.9: 150 kVA are
135 kW.

## Which field

| Field | What goes in |
|---|---|
| `synchronous` | Generators coupled to the grid without an inverter that run at grid frequency: many combined heat and power, biogas and hydro plants |
| `non_synchronous` | Solar, wind, fuel cells, asynchronous generators, everything behind an inverter |
| `storage` | Batteries with their own inverter on the AC side, even if they never feed into the public grid |

Synchronous generators make one plant only if they share a controller or a transformer. If yours do
not, zerez may name a higher type than needed, never a lower one.

## `feed_in`: what was agreed

The maximum active power that may flow into the grid at this point, agreed with the grid
operator. It can be lower than the installed power, for example when a controller limits it, and
it can be zero.

## `voltage`: at the connection point

| Value | Voltage |
|---|---|
| `low` | up to 1 kV |
| `medium` | above 1 kV and below 110 kV |
| `high` | 110 kV and above |

A 60 kV connection is `medium` here: the rule has no other border.

## Exact numbers

270 kW and 500 kW are limits, so power is exact to the milliwatt. zerez takes whole numbers and
decimal text with a point. It refuses `float`, a decimal comma and more than six decimals:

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
