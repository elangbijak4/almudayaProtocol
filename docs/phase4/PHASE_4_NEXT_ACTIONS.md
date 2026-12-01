# Phase 4 Next Actions for Rust-enabled Maintainer

1. Install Rustup and Rust 1.100.1 using the committed `rust-toolchain.toml`.
2. Run `cargo generate-lockfile`; review exact versions, checksums, features and transitive graph.
3. Run `cargo check --workspace --all-targets`; resolve manifest/source issues without weakening TLS feature policy.
4. Commit `Cargo.lock`; CI uses `--locked` and fails if it is absent.
5. Execute CI on Ubuntu and Windows; capture logs as evidence.
6. Implement trust-material manager and certificate identity APIs only after the Rustls 0.23.46 CRL API is verified on both verifier directions.
7. Add PKI fixtures and the test matrix; do not add live network listener or discovery code yet.
8. Close G4-01 through G4-06 with evidence before requesting owner approval to enter networking implementation.
