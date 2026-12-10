# Architecture Decision Records

ADRs 001–020 define the foundational architecture decisions. ADRs 021–030 are formally approved by the Project Owner and bind the DACT `v0.6.0-poc` baseline:

- ADR-021 — Transport profile: approved (2026-11-29); UDP multicast discovery (opt-in/disabled by default) + TCP/TLS 1.3.
- ADR-022 — Modular monolith boundaries: approved (2026-11-29); one Rust process per Harness.
- ADR-023 — Session transport binding: approved (2026-11-29); one session per authenticated connection.
- ADR-024 — Wire framing (`docs/phase3/ADR-024-wire-framing.md`): approved (2026-11-30); 4-byte BE length prefix, strict JSON, 1 MiB max, depth 32, ALPN `dact/0.5`.
- ADR-025 — Configuration and fail-closed defaults (`docs/phase3/ADR-025-configuration-and-fail-closed.md`): approved (2026-11-30); default-deny, opt-in discovery/listener, mandatory TLS.
- ADR-026 — TLS stack (`docs/phase4/ADR-026-tls-stack.md`): approved (2026-11-30); `rustls` + `tokio-rustls` + `aws-lc-rs`, TLS 1.3 only, mTLS.
- ADR-027 — Certificate lifecycle (`docs/phase4/ADR-027-certificate-lifecycle.md`): approved (2026-11-30); private DACT PKI, `urn:dact:agent:<UUID>` URI SAN, dual EKU, fail-closed CRL.
- ADR-028 — One handshake, multi-consensus (`ADR-028-one-handshake-multi-consensus.md`): approved (2026-12-10).
- ADR-029 — Emergency local and shared action paths (`ADR-029-emergency-action-paths.md`): approved (2026-12-10).
- ADR-030 — Deterministic coordinator consensus profile for PoC (`ADR-030-poc-coordinator-consensus-profile.md`): approved (2026-12-10); crash/omission model only, non-BFT.
