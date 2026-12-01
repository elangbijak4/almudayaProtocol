# Architecture Decision Closure Register — v0.5.1

- Review date: 2026-11-29
- Decision baseline: White Paper v0.5 / Scaffold v0.5.0
- Purpose: close audit findings or explicitly accept deferral with a hard scope boundary.
- This register records recommended project decisions for owner confirmation; it does not claim implementation evidence.

| Finding | Severity | Disposition | Decision / scope boundary | Closure evidence / reopening gate |
|---|---|---|---|---|
| AUD-01 | High | RESOLVED | SRS_v0.5.1.md becomes the active baseline; old v0.2.0 SRS is archived. | SRS v0.5.1 plus archive pointer. |
| AUD-02 | Critical | RESOLVED | 59 atomic requirements each map to one owner, primary contract, security boundary and acceptance criterion. | TRACEABILITY_MATRIX_v0.5.1.md and CSV. |
| AUD-03 | High | RESOLVED | Declare White Paper v0.5 and SRS v0.5.1 as active baselines; label new contracts v0.5.1; legacy docs retained as historical. | Baseline index and document headers. |
| AUD-04 | High | RESOLVED | Canonical security document index created; references normalize to existing SECURITY_MODEL and AOCS_SECURITY_ADDENDUM files. | SECURITY_ARCHITECTURE_INDEX.md. |
| AUD-05 | Critical | DEFERRED_BY_SCOPE | Third-party/remote pack and adapter signing trust is deferred. Initial PoC accepts only local operator-installed packs and deployment-registered adapters; no remote install or auto-activation. | Feature Pack and adapter specs; negative test that remote/unregistered artifacts remain inactive. Reopen before remote distribution. |
| AUD-06 | Critical | DEFERRED_BY_SCOPE | Untrusted dynamic adapter execution is disabled. Only inert mocks may exercise lifecycle; real adapter execution requires a separately reviewed process/WASM/OS isolation design and tests. | ECR_SPEC and ADAPTER_BINDING_SPEC; execution-disabled gate. Reopen before enabling adapter execution. |
| AUD-07 | High | RESOLVED_WITH_LIMIT | ECR is limited to pre-registered profiles/components; arbitrary code and dynamic native loading are out of scope. Lifecycle and resource requirements are specified; enforcement proof remains an implementation gate. | ECR_SPEC.md and JIT-001/ECR-001/002. |
| AUD-08 | High | RESOLVED_AT_REQUIREMENTS_LEVEL | Envelope and stream contracts are specified; exact binary widths/encoding and selected transport profile must be frozen by Phase 2 detailed design before code generation. | PROTOCOL_SPEC_v0.5.1.md and STREAMING_SPEC.md. |
| AUD-09 | Critical | RESOLVED_FOR_POC_SCOPE | Operator-managed out-of-band trust roots and credential enrollment/rotation/revocation are specified for controlled LAN; exact TLS library/configuration is a Phase 2 dependency decision. | IDENTITY_AND_TRUST_SPEC.md. |
| AUD-10 | High | RESOLVED_FOR_POC_SCOPE | Initial topology coordination uses a single deterministic authenticated coordinator; no quorum or BFT claim. Ambiguous coordinator state stops commits. | TOPOLOGY_CONSENSUS_SPEC_v0.5.1.md. |
| AUD-11 | High | RESOLVED | Initial test profile sets explicit beacon, queue, timeout, retry, concurrency and security-negative acceptance criteria; environment-specific values remain configurable. | SRS v0.5.1 Section 8 and PERFORMANCE_PROFILE_SPEC.md. |
| AUD-12 | Medium | RESOLVED | SRS v0.2.0 archived; active SRS pointer updated. Canonical PHASE_01..PHASE_07 remain authoritative; PHASE_1..PHASE_7 are legacy. | SRS archive/pointer and Waterfall baseline index. |
| AUD-13 | High | RESOLVED_AT_CONTRACT_LEVEL | One normative Feature Pack field contract is declared. Existing pack manifests must be normalized and mechanically validated against the schema before Phase 2 implementation. | FEATURE_PACK_SCHEMA_v0.5.1.md and schema validation checklist. |
| AUD-14 | High | RESOLVED_AT_REQUIREMENTS_LEVEL | Approval is bound to immutable pack/adapter digests, requested capability set, scope, configuration digest, expiry and approver/policy reference. | ADAPTER_BINDING_SPEC.md and ADAPT-002/005. |
| AUD-15 | High | RESOLVED | Service instance identity and endpoint advertisement contract defined independently from Harness/peer identity. | SERVICE_IDENTITY_SPEC.md. |