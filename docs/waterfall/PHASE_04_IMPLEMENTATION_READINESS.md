# Phase 4 — Implementation Readiness and Dependency Closure

- Status: **READY TO INITIATE — GATED WORK PACKAGE**
- Baseline: DACT v0.5.1, Phase 1–3 approved
- Phase 4 objective: turn approved design contracts into a reproducible, testable implementation plan and close mandatory technical gates before network implementation.

## Workstreams

1. **Rust toolchain and CI** — pin toolchain, target platforms, reproducible build settings, lint/test commands, dependency audit and CI workflow.
2. **TLS implementation selection** — evaluate candidate Rust TLS stacks for TLS 1.3, ALPN, mTLS, certificate parsing, platform support, maintenance/security posture and licensing; record the selected crate/version in a new ADR.
3. **Trust and identity** — define trust-anchor provisioning, certificate-to-agent identity mapping, peer authorization inputs, trust-store ownership and rotation/revocation behavior.
4. **Certificate lifecycle** — define issuance/provisioning, renewal, expiry, rotation, revocation, clock-skew behavior, failure handling and operator procedures.
5. **Wire contract completion** — finalize payload schemas, error registry, version negotiation rules and parser implementation dependency; add malformed-input and resource-exhaustion test cases.
6. **Implementation decomposition** — map each approved contract to crate-level tasks, interfaces, tests, owners and dependency order.

## Mandatory gates before network implementation

- GATE-01: TLS crate and exact versions selected, pinned and justified.
- GATE-02: trust-store and certificate lifecycle operational design approved.
- GATE-03: certificate identity mapping and authorization boundary specified.
- GATE-04: required message/payload schemas and error semantics frozen.
- GATE-05: parser dependencies, limits, fuzzing and malformed-input test plan approved.
- GATE-06: supported OS/target matrix and CI build/test pipeline reproducible.

## Exit criteria

Each gate has an evidence artifact, review result and explicit status. No gate may be marked PASS based solely on a design intention. At minimum, CI must demonstrate compilation and automated tests for the selected toolchain and target matrix. TLS interoperability and certificate lifecycle tests must be run before enabling network-facing implementation beyond isolated mocks.

## Explicit non-goals

No production deployment, no custom cryptography, no QUIC, no application-level multiplexing, no remote Feature Pack distribution, and no untrusted adapter execution. Topology mutation of physical network infrastructure remains out of scope.


## Candidate outputs prepared (2026-11-30)
- `docs/phase4/TLS_CANDIDATE_EVALUATION_v0.5.1.md`
- `docs/phase4/CERTIFICATE_LIFECYCLE_DESIGN_v0.5.1.md`
- `docs/phase4/ADR-026-tls-stack.md` (owner approval pending)
- `docs/phase4/ADR-027-certificate-lifecycle.md` (owner approval pending)

These documents are design candidates only. They do not close GATE-01/02/03: exact dependency pins, trust-store integration, identity mapping, CRL enforcement, and platform validation still require implementation evidence and owner review.
