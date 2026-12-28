# As in CI: a warning is an error.
export RUSTFLAGS := "-D warnings"

default: ci

# Everything CI gates on, runnable locally; side by side where the build lock allows.
[parallel]
ci: test lint no-std deny msrv package python sdist site-build

# Missing tools, each with the command that installs it.
doctor:
    #!/usr/bin/env bash
    missing=0
    check() { if ! eval "$2" >/dev/null 2>&1; then echo "missing: $1, install with: $3"; missing=1; fi; }
    check "Rust (stable)"      "cargo --version"                    "https://rustup.rs"
    check "Rust 1.85 (MSRV)"   "rustup run 1.85 cargo --version"    "rustup toolchain install 1.85"
    check "nightly (fuzzing)"  "rustup run nightly cargo --version" "rustup toolchain install nightly"
    check "thumbv7em target"   "rustup target list --installed | grep -q thumbv7em-none-eabihf" "rustup target add thumbv7em-none-eabihf"
    check "cargo-deny"         "cargo deny --version"               "cargo install --locked cargo-deny"
    check "cargo-fuzz"         "cargo +nightly fuzz --version"      "cargo install --locked cargo-fuzz"
    check "cargo-mutants"      "cargo mutants --version"            "cargo install --locked cargo-mutants"
    check "zola (site)"        "zola --version"                     "https://www.getzola.org/documentation/getting-started/installation/"
    check "uv (Python)"        "uv --version"                       "https://docs.astral.sh/uv/"
    [ $missing = 0 ] && echo "all tools present"

# Without features, with all of them, and with each one alone.
test:
    cargo test --locked
    cargo test --locked --all-features
    cargo test --locked --features serde
    cargo test --locked --features register
    cargo test --locked --features client

lint:
    cargo fmt --all -- --check
    cargo clippy --locked --workspace --all-targets --all-features
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features

fmt:
    cargo fmt --all

# The core: no std, no allocator, so no file, clock or network. `register`: an allocator, no std.
no-std:
    cargo build --locked --target thumbv7em-none-eabihf
    cargo build --locked --features serde,register --target thumbv7em-none-eabihf

deny:
    cargo deny --locked check

# The oldest Rust the crate promises.
msrv:
    cargo +1.85 test --locked --all-features

# What crates.io would get.
package:
    cargo package --locked --allow-dirty

# The Python package: build, format, lint, types, tests.
python:
    bash tools/python-check.sh

# Install from the source archive that PyPI gets.
sdist:
    bash tools/python-sdist.sh

# Fuzz every parser and the reader of register answers, each for the given seconds.
fuzz seconds="60":
    cargo +nightly fuzz run parse -- -max_total_time={{seconds}} -timeout=5
    cargo +nightly fuzz run register -- -max_total_time={{seconds}} -timeout=5

# Ask the real register a few small questions, from Rust and Python. Never in CI.
live: python
    cargo test --locked --features client --test client -- --ignored --nocapture
    cd python && ../target/python/bin/pytest -q -m live

# Change the code in small ways and see that a test fails each time. Needs cargo-mutants.
mutants:
    RUSTFLAGS= cargo mutants --all-features -p zerez --output target --jobs 6 --timeout 20

# A million numbers in under a second.
speed:
    cargo test --locked --release --test hostile -- --ignored --nocapture

# The documentation site, with live reload.
site:
    zola --root site serve

# The site, with its internal links checked.
site-build:
    zola --root site build
