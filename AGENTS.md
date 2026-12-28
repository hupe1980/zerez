# AGENTS.md

Guidance for coding agents (and people) working on `zerez`.

## What this is

Which proof a German generating plant needs under NELEV § 2, checked ZEREZ numbers, and what a
certificate's status means; optionally, what the register says about it. One crate at the repository
root, a Python package over it.

| Path | What |
|---|---|
| `src/nelev.rs` | `ConnectionPoint`, `Plant`, `Proof`: the rule of § 2; `Dispute`: texts that ask for less; `Eaav` |
| `src/certificate.rs` | `Certificate`, `Status`, `Use`, `Usability` |
| `src/register.rs`, `src/client.rs` | Questions and answers of the register (feature `register`, no I/O); the client (feature `client`) |
| `src/number.rs`, `src/power.rs` | Parsed values; `src/text.rs` is their serde |
| `tests/cases/*.tsv` | The cases that Rust **and** Python run |
| `tests/register/*.json` | Recorded answers of the real register |
| `tests/cases.rs`, `tests/hostile.rs` | The runner; generated input and every combination |
| `tests/register.rs`, `tests/client.rs` | Recorded answers without a network; the client against a local server |
| `python/` | PyO3 bindings, type stub, the command (`zerez/__main__.py`), tests |
| `fuzz/` | One target over every parser, one over register answers; outside the workspace |
| `site/` | The documentation (Zola) in English, `page.md`, and German, `page.de.md`. Its examples are tests |

## Commands

```sh
just doctor      # missing tools, with install commands
just test        # Rust tests and the examples of README and site
just python      # the Python package: format, lint, types, tests
just lint        # fmt, clippy, rustdoc, warnings denied
just ci          # everything CI runs, except fuzzing
just fuzz 60     # fuzz for 60 s (nightly)
just mutants     # does a test fail for every small change of the code?
just live        # a few small questions to the real register; never in CI
just speed       # a million numbers in under a second
just site        # the site, with live reload
```

## Rules

1. **Every rule cites** paragraph and sentence. No citation, no rule. The technical rules
   (VDE-AR-N) are paid texts: named, never copied.
2. **Never guess.** An unknown status, a missing date or a contradictory plant is reported as such.
   No input has a default.
3. **A rule change starts in `tests/cases/`**, with both sides of every limit.
4. **Rust and Python have the same names and answers.** Change `python/zerez/_native.pyi`,
   `python/zerez/__init__.py` and the docs together with the bindings.
5. No `unsafe`, no panic on input, no floating point. No network, clock or file, except in
   `src/client.rs`, `python/zerez/register.py` and the commands over it.
6. Say "well formed", never "valid" or "real", about a parsed number.
7. In a Python example, the line after each `print` is a comment with the output. It is tested.
8. Change both languages of a page together: same code, sections, tables and links. It is tested.
9. Published text (README, site, comments) stands on its own: it never cites local working notes.
10. MSRV is 1.85. Before 1.0 a breaking change is a hard cut with a CHANGELOG entry.

## Do not touch

- The names of the release workflow and its environments (`release.yml`, `crates-io`, `pypi`): both
  registries trust exactly these.
- Paths listed in `.gitignore` as local working notes: they are not part of the repository.
