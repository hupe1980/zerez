```console
$ uvx zerez proof --synchronous 0 --non-synchronous 300 --storage 0 --feed-in 250 --voltage medium
300 kW installed behind the connection point
for every plant: the low-voltage rules with the frequency settings of the medium-voltage rules, island detection off, and a decoupling protection for the whole connection point (EAAV § 3(1), (2))

non_synchronous, type B: a test record of the decoupling protection and valid unit and component certificates, all issued under the low-voltage rules; without them, a plant certificate and a declaration of conformity (NELEV § 2(4) s. 2)
  - Einheiten- und Komponentenzertifikate
  - Prüfprotokoll für den Entkupplungsschutz

$ uvx zerez lookup ZE-03XE-6IF6-0001 --day 2026-12-28
ZE-03XE-6IF6-0001: PIKO CI 100, KOSTAL Industrie Elektrik GmbH & Co. KG, 100 kW
  Certificate, Valid / Ongoing, from 2023-11-06, no last day
  VDE-AR-N 4105:2018-11
  first connection: usable: the certificate is valid
  in operation: usable: the certificate is valid
```
