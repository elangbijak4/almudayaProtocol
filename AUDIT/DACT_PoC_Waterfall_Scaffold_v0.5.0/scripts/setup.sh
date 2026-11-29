#!/usr/bin/env bash
set -euo pipefail
rustup show
cargo --version
rustc --version
cargo fmt --all -- --check
cargo check --workspace
