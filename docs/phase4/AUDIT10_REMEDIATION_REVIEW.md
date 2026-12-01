# AUDIT10 Remediation Review

## Applied fixes

1. Lockfile handoff now requires `cargo generate-lockfile` at the AUDIT10 root. The AUDIT9 lockfile is explicitly rejected as stale because manifests changed.
2. Rust source formatting issues reported in AOCS, protocol, and security modules have been reformatted.
3. Security audit workflow now verifies a non-empty lockfile, runs `cargo metadata --locked`, and invokes `cargo audit --file Cargo.lock`. The `cargo audit --locked` CLI misuse is removed.
4. Protocol depth enforcement now checks when a container is entered. Exactly 32 nested containers are accepted; 33 are rejected, including empty containers.
5. Duplicate-key diagnostics encode the key as hex in a dedicated sentinel and recover the exact key without retaining serde_json's line/column suffix. Error classification uses dedicated sentinels rather than generic substrings such as `depth>`.
6. Added exact 1 MiB valid frame test and exact depth-boundary tests.
7. Certificate fixture now configures a DACT agent URI SAN and both `clientAuth` and `serverAuth` EKUs. The test no longer serializes the private key.
8. Network connector test explicitly selects the AWS-LC provider and TLS 1.3.

## Test inventory

- `dact-protocol`: 14 unit tests covering framing, JSON strictness, duplicate keys, nesting boundaries, exact maximum frame size, and round-trip encoding.
- `dact-security`: 2 fixture/provider tests.
- `dact-network`: 1 configuration-construction test.
- Total: 17 unit tests.

## Verification boundary

This authoring environment has no Rust toolchain (`cargo`/`rustc` unavailable). Therefore `cargo fmt`, lockfile generation, compilation, test execution, Clippy, and GitHub Actions have **not** been executed here. The changes are source-level remediation candidates. The project owner must generate the AUDIT10 lockfile and run the handoff commands.

The rcgen 0.14.10 API used for `CertificateParams`, URI SAN, and dual EKU was checked against the crate documentation. This is API-source verification, not a local Rust compilation result.
