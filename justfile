set shell := ["bash", "-eu", "-o", "pipefail", "-c"]

args := ""

# ------------------------
# Build & Run
# ------------------------

build:
    cargo build

release:
    cargo build --release

run:
    cargo run -- {{args}}

# ------------------------
# Tests
# ------------------------

test:
    cargo test

# unit tests (src/)
test-unit:
    cargo test --lib

# integration tests (tests/)
test-int:
    cargo test --tests

# verbose
test-verbose:
    cargo test -- --nocapture

# ------------------------
# Quality
# ------------------------

fmt:
    cargo fmt

lint:
    cargo clippy --all-targets -- -D warnings

check: fmt lint test

# ------------------------
# Coverage (opcional)
# required: cargo install cargo-tarpaulin
# ------------------------

coverage:
    cargo tarpaulin --out Html

# ------------------------
# Maintenance
# ------------------------

clean:
    cargo clean

