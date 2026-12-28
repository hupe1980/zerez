# zerez

ZEREZ, the German register of unit and component certificates, for Rust and Python.

> Experimental: pre-1.0, the API can change.

Before a solar inverter, a battery or a wind turbine is connected to a German grid, its
operator proves that it meets the technical connection rules. The
Elektrotechnische-Eigenschaften-Nachweis-Verordnung (NELEV) says which proof a plant
needs, and the certificates are kept in ZEREZ, the Zentrales Register für Einheiten- und
Komponentenzertifikate. Grid operators, installers and planners look up the same numbers
and apply the same rule.

The goal of this crate:

- ZEREZ numbers for certificates and units, as checked types.
- Looking up a certificate or a unit, and whether it is valid, expired or replaced.
- The proof a plant needs, from its installed power, feed-in power and voltage level,
  cited by paragraph.

This release reserves the name; it holds none of this yet.

This project is independent of the operator of the register. It is not legal advice: the
regulation and the register decide.

Dual-licensed under MIT or Apache-2.0.
