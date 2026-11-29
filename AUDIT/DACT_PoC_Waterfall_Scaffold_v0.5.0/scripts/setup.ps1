$ErrorActionPreference = "Stop"
rustup show
cargo --version
rustc --version
cargo fmt --all -- --check
cargo check --workspace
