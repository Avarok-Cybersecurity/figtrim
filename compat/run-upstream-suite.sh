#!/usr/bin/env bash
# Runs dtoa-short 0.4.0's own test file, unmodified, against figtrim.
#
# tests/basic.rs is fetched at a pinned commit into a scratch package whose library is named
# `dtoa_short` and only re-exports figtrim. It is never committed to this repository and is not
# meant to be read: only the pass/fail output matters.
#
# Usage: compat/run-upstream-suite.sh <work-dir> [--release]
set -euo pipefail

COMMIT=5aef6b4533b61bb662f9b09bf6afd1da219da7d4
URL="https://raw.githubusercontent.com/upsuper/dtoa-short/${COMMIT}/tests/basic.rs"

work=${1:?usage: run-upstream-suite.sh <work-dir> [--release]}
profile=${2:-}
root=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$work/shim/src" "$work/shim/tests"
cat > "$work/shim/Cargo.toml" <<TOML
[package]
name = "dtoa-short-shim"
version = "0.0.0"
edition = "2021"
publish = false

[lib]
name = "dtoa_short"

[dependencies]
figtrim = { path = "${root}" }

[dev-dependencies]
dtoa = "1"
float-cmp = "0.4"

[workspace]
TOML
printf '%s\n' '#![no_std]' 'pub use figtrim::{write, DtoaResult, Error, Floating, Notation};' > "$work/shim/src/lib.rs"
curl -fsSL --retry 3 -A figtrim-ci -o "$work/shim/tests/basic.rs" "$URL"

cd "$work/shim"
# Only the summary, the failing test names and their assertion messages are printed.
cargo test $profile 2>&1 | grep -E '^(test |test result|error|failures:|---- |thread .* panicked|  left|  right)'
exit "${PIPESTATUS[0]}"
