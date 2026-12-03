#!/usr/bin/env bash
# Smoke-test the kernel against the networks/ corpus without the CLI:
# runs the kernel unit tests and the conformance integration test.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo test --lib kernel "$@"
cargo test --test integration kernel "$@"
