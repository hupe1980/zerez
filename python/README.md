# zerez

Before a solar plant, a battery or a wind turbine is connected to the German grid, its operator
has to prove that it meets the technical rules. zerez says **which proof the regulation (NELEV)
asks for**, and names the paragraph. It also checks **ZEREZ numbers**, and says **what a
certificate's status means** for a new or a running plant. If you want, it **looks the
certificate up** in the register. Typed, no dependencies.

NELEV is the German regulation on this proof; ZEREZ is the public register of the certificates used for
it. [Both explained](https://hupe1980.github.io/zerez/docs/background/)

> Experimental: pre-1.0, the API can change.

```sh
pip install zerez
```

```python
from zerez import GERMAN, ConnectionPoint

point = ConnectionPoint(  # kW behind the connection point, planned and already there
    synchronous=0,  # combined heat and power, biogas, hydro
    non_synchronous=270,  # solar, wind, everything behind an inverter
    storage=130,
    feed_in="269.9",  # agreed with the grid operator
    voltage="medium",  # "low", "medium" or "high" (110 kV and above)
)
proof = point.proof("non_synchronous")

print(proof.citation)
# NELEV § 2(4) s. 2
print([GERMAN[document] for document in proof.documents])
# ['Einheiten- und Komponentenzertifikate', 'Prüfprotokoll für den Entkupplungsschutz']
```

Power is AC active power in kilowatts, not module power (kWp): an `int`, a `Decimal` or text. A
`float` is refused, because 270 kW is a limit and must stay exact.

```python
from datetime import date
from zerez import Certificate, UnitNumber, kind_from_register, status_from_register

unit = UnitNumber(" ze-r018-rv36-0001 ")
print(unit, unit.certificate)
# ZE-R018-RV36-0001 ZE-R018-RV36

certificate = Certificate(
    kind=kind_from_register("Zertifikat"),  # the register's own text
    status=status_from_register("abgelaufen"),
    valid_from=date(2021, 3, 1),
    valid_until=date(2026, 2, 28),
)
print(certificate.usable_for("first_connection", date(2026, 12, 28)))
# not usable: the certificate has expired (NELEV § 5(5) s. 2)
print(certificate.usable_for("in_operation", date(2026, 12, 28)))
# usable: the certificate has expired (NELEV § 5(5) s. 1)
```

## Ask the register

```python
from datetime import date
from zerez.register import Register

entry = Register().unit("ZE-03XE-6IF6-0001")  # None if the register does not have it
print(entry.model, entry.technical_rules)
# PIKO CI 100 VDE-AR-N 4105:2018-11
print(entry.certificate.usable_for("first_connection", date(2026, 12, 28)))
# usable: the certificate is valid
```

`RegisterError` means that there was no answer. Only `zerez.register` uses the network. The
interface is the one behind the register's own search page: no account, but undocumented. The
register's [terms of use](https://www.zerez.net/eula) do not mention programs: settle your use with
its operator. [More on the lookup](https://hupe1980.github.io/zerez/docs/register/)

## Without code

```console
$ uvx zerez proof --synchronous 0 --non-synchronous 270 --storage 130 --feed-in 270 --voltage medium
$ uvx zerez number ze-r018-rv36-0001
$ uvx zerez use --kind Zertifikat --status abgelaufen --valid-from 2021-03-01 --valid-until 2026-02-28 --day 2026-12-28
$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
$ uvx zerez search PIKO CI
```

`--json` prints the answer for other programs; `--csv FILE` writes a table for a spreadsheet.

## Good to know

Bad input raises `ZerezError`, a `ValueError` that says what is wrong and where.

A well-formed number may still not exist: only the register knows. zerez is not legal advice, and it
is independent of the register and its operator.

[Documentation](https://hupe1980.github.io/zerez/) ·
[Deutsch](https://hupe1980.github.io/zerez/de/) ·
[Source and issues](https://github.com/hupe1980/zerez)

MIT or Apache-2.0, at your option.
