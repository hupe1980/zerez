# Changelog

## 0.1.1 (2026-12-28)

- **Fixed:** for a plant in operation, a certificate was "usable" even before its first day. Now a
  person decides (`not_yet_valid`).
- **EAAV:** new answer `SettingsProtectionAndMonitoring`, in Python
  `settings_protection_and_monitoring`, where the agreed feed-in is below 54 % of the installed
  power. It was `SettingsAndProtection`.

## 0.1.0 (2026-12-28)

The first release with functions, for Rust, Python and the command line.

- **Proof:** the documents NELEV § 2 asks for, with the paragraph, the distance to the simpler
  proof, and the text that asks for less where one does. What EAAV § 3 adds.
- **Numbers:** ZEREZ numbers of certificates and units as checked types.
- **Status:** whether a certificate can be used for a first connection or a plant in operation.
- **Register:** look up and search units and certificates, and which one replaces another. Rust
  features `client` and `register`; Python `zerez.register`.
- **Command:** `zerez proof`, `number`, `use`, `lookup` and `search`, as text, JSON or CSV.

## 0.0.1 (2026-12-28)

- The name, reserved on crates.io and PyPI; no function yet.
