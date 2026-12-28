# Security policy

zerez parses text and says which proof a plant needs and whether a certificate can be used. A
panic, unbounded work or a silently wrong answer on any input is a bug. The gravest one is
"usable" or a lighter proof where the regulation says otherwise; please report it privately.

There is no `unsafe`. Without the register client, zerez uses no network, clock or file, and an error
message holds at most one character of the input, escaped if it cannot be printed.

The register client (feature `client`, `zerez.register`, the commands `lookup` and `search`) treats
every answer as untrusted. It checks the certificate of the server, follows no redirect, reads at
most 8 MiB within a time limit, and names what it cannot read instead of guessing. It sends only the
numbers and words you ask for. An answer that was cut off is an error, not a shorter answer. The
command escapes control characters from the register, and in a CSV file it marks a cell that a
spreadsheet would run as a formula as text. Texts of an entry are otherwise as the register has
them: escape them before you put them in a page.

## Reporting

Please report vulnerabilities privately through
[GitHub security advisories](https://github.com/hupe1980/zerez/security/advisories/new)
rather than a public issue. Include the input if you can.

## Supported versions

Until 1.0, only the latest release receives fixes.
