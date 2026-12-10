# Cargo.lock status — v0.6.0-poc

`Cargo.lock` has been generated with `cargo generate-lockfile` and committed at the workspace root for `0.6.0-poc` (`rust-toolchain.toml` channel `1.100.1`, workspace MSRV `1.88`, `135` locked crate dependencies).

- All CI lint, build, test, and dependency audit workflows (`DACT CI` and `Dependency Audit`) enforce `--locked` against the committed `Cargo.lock`.
- Pass 1 CI verified `cargo metadata --locked`, `cargo test --workspace --locked`, and `cargo audit --file Cargo.lock` (0 vulnerabilities across 135 dependencies).
- If `Cargo.toml` dependencies change in a future phase, regenerate `Cargo.lock` with `cargo generate-lockfile` rather than editing it manually.
