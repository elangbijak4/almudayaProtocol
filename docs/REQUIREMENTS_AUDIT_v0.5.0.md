# DACT White Paper v0.5 ↔ Scaffold v0.5.0 — Comprehensive Requirements Audit

- Audit date: 2026-11-29
- Baseline documents: `reference/DACT_White_Paper_English_Publication_Edition_v0.5.pdf` and this scaffold
- Audit type: architecture/requirements traceability review (documentary and static)
- Status: **Audit completed; Phase 1 approval NOT RECOMMENDED yet**
- Decision scope: identify whether each material requirement has an accountable owner, contract/specification,
  security boundary and objectively testable acceptance evidence.

## 1. Executive determination

The v0.5.0 scaffold captures most major architectural domains and the newly accepted ADR-020 decision.
However, it does **not yet provide complete end-to-end requirements traceability** from the White Paper
to implementation ownership and testable acceptance criteria.

The most important gaps are:
1. The SRS remains labelled v0.2.0 and does not incorporate the White Paper v0.5 additions (Chapters 25–29).
2. `TRACEABILITY_MATRIX_v0.5.md` covers only 12 selected newer requirements; it does not map the original
   SRS FR/NFR set or the full White Paper requirements to owners, contracts, security controls and tests.
3. Several contracts are still conceptual or underspecified: wire protocol, identity/trust provisioning,
   negotiation semantics, stream lifecycle, JIT/ECR runtime, CF/DTF retention and reconstruction, and
   topology consensus/partition behavior.
4. AOCS/DSR adapter governance is architecturally clear, but concrete adapter interface, artifact trust,
   authorization binding, isolation enforcement and revocation semantics remain design gates.
5. Some documents are stale or inconsistent in versioning and terminology, and some acceptance criteria
   are descriptive rather than measurable.

No implementation, Cargo compilation, runtime, security, performance or interoperability test is claimed
by this audit. This is a requirements and architecture review only.

## 2. Audit method and status vocabulary

Each requirement is checked across four mandatory dimensions:
- **Owner**: one accountable component (not merely a list of possible components).
- **Contract**: a versioned specification, schema, state machine or API boundary.
- **Security**: explicit trust boundary, authorization rule, failure behavior and resource/privacy control.
- **Acceptance**: observable pass/fail evidence with defined test conditions.

Status:
- **COVERED** — all four dimensions are sufficiently represented at requirements level.
- **PARTIAL** — owner or contract exists, but one or more dimensions need precision.
- **GAP** — no adequate owner/contract/security/acceptance traceability.
- **OUT OF SCOPE** — explicitly excluded from the approved initial PoC baseline.
- **RESEARCH** — conceptual/research item; not a release requirement unless promoted.

## 3. Requirement traceability audit

| ID | Requirement area | Accountable owner | Contract / specification | Security boundary | Acceptance evidence | Status |
|---|---|---|---|---|---|---|
| BASE-01 | Model-independent Harness identity and deterministic operation | Harness / Core | SAD, SRS, ROLE_SYMMETRY_SPEC | Model is not identity or authority; deterministic fallback | Run discovery/handshake/session workflows with intelligence backend disabled | PARTIAL |
| BASE-02 | Control-plane/data-plane separation; no LLM in packet path | Harness / Protocol / Network | SAD, EVENT_DRIVEN_RUNTIME_SPEC, PROTOCOL_SPEC | Model excluded from fast path; bounded deterministic handlers | Trace proves payload transfer and packet handling do not invoke inference | PARTIAL |
| DISC-01 | Scoped LAN discovery and configurable transport | Discovery | DISCOVERY_SPEC, discovery schema | Interface/scope allowlist; no unauthorized scanning | Multicast test on authorized isolated LAN; scope violation rejected | PARTIAL |
| DISC-02 | Beacon boundedness, replay defense and rate limiting | Discovery | DISCOVERY_SPEC, PROTOCOL_SPEC | Size cap, TTL, sequence/nonce, deduplication, rate limit | Fuzz, replay, flood, oversized datagram and amplification tests with thresholds | PARTIAL |
| PEER-01 | Peer Directory lifecycle, leases and provenance | Peer Directory | PEER_DIRECTORY_SPEC | Unverified candidates remain untrusted; expiry/revocation | Deterministic lease, expiry, stale and revoke transition tests | PARTIAL |
| AUTH-01 | Stable peer identity, trust roots and mutual authentication | Security / Identity | SECURITY_MODEL, HANDSHAKE_SPEC | Explicit trust roots, revocation, credential storage and rotation | Positive/negative mTLS or selected transport identity tests | GAP |
| HS-01 | Handshake state machine and transcript binding | Handshake | HANDSHAKE_SPEC, PROTOCOL_SPEC | Fail closed; downgrade/replay/transcript mismatch rejection | State-transition model tests, timeout and negative handshake suite | PARTIAL |
| NEG-01 | Capability/profile negotiation and version compatibility | Negotiation | HANDSHAKE_SPEC, PROTOCOL_SPEC | Schema validation, no silent downgrade, unsupported critical version rejection | Deterministic negotiation matrix incl. incompatible versions and counter-proposals | PARTIAL |
| SESS-01 | Session lifecycle, graceful close and cleanup | Session Manager | HANDSHAKE_SPEC, MANY_TO_MANY_SESSION_SPEC | No payload before ESTABLISHED; bounded drain/cancel | Close, timeout, abort, cleanup and resource reclamation tests | PARTIAL |
| ROLE-01 | Contextual initiator/responder/requester/provider/sender/receiver roles | Harness / Session Manager | ROLE_SYMMETRY_SPEC | Role never grants privilege | Same binary initiates and accepts; roles differ across concurrent sessions without privilege change | PARTIAL |
| M2M-01 | Concurrent inbound/outbound sessions with N/M independent | Session Manager | MANY_TO_MANY_SESSION_SPEC | Per-session state, credential, authorization and resource isolation | N != M test; configured admission limits; load and churn tests | PARTIAL |
| M2M-02 | Backpressure, fairness, multiplexing and overload | Session Manager / Transport | MANY_TO_MANY_SESSION_SPEC | Bounded queues, quotas, cancellation, transport-specific semantics | Saturation test verifies bounded memory, fairness and no cross-session leakage | PARTIAL |
| DATA-01 | Framing, serialization, payload integrity and transport behavior | Protocol / Network | PROTOCOL_SPEC (draft) | Authenticated channel, size limits, parser hardening | Golden wire fixtures, fuzzing, compatibility and payload integrity tests | GAP |
| STREAM-01 | Streaming lifecycle, ordering, flow control and backpressure | Protocol / Session Manager | STREAMING.md, EVENT_DRIVEN_RUNTIME_SPEC | Per-stream authorization, bounded buffers, cancellation | Stream ordering/flow-control/cancel/reconnect tests per transport | GAP |
| MCP-01 | MCP tool allowlists and read/propose/mutate separation | MCP / Policy | MCP_SPEC | Mutation disabled in baseline; explicit approval and least privilege | Denied tool, malformed input/output, prompt injection and policy bypass tests | PARTIAL |
| INTEL-01 | Replaceable cloud/local/rule intelligence backend | Intelligence / Harness | SAD, SRS, intelligence abstraction in architecture docs | Backend output is untrusted; no authority to grant permissions | Contract tests across rule/local/cloud adapters; deterministic fallback | PARTIAL |
| NET-01 | Network observation provenance and metric quality | Network / TSE | TOPOLOGY_SELECTION_SPEC, TOPOLOGY_SPEC | Peer metrics are untrusted; spoofing/staleness and source provenance | Forged/stale metric tests; selection rejects invalid observations | PARTIAL |
| TOPO-01 | Versioned topology graph manifest and validation | Topology Model | TOPOLOGY_SPEC | Membership, edge, path, trust and resource constraints | Schema/graph property tests incl. prohibited paths and stale epochs | PARTIAL |
| TCE-01 | Consensus membership, quorum, epochs and partition behavior | TCE | TOPOLOGY_CONSENSUS_SPEC | Consensus is not authorization; loss of quorum blocks commit | Coordinator baseline tests; quorum loss, partition, duplicate vote and split-brain tests | PARTIAL |
| TSE-01 | Constraint-first topology selection | TSE | TOPOLOGY_SELECTION_SPEC | Hard constraints cannot be outweighed by scoring | Property tests prove prohibited candidates are never selected | PARTIAL |
| TMR-01 | Staged topology morphing, health verification and rollback | TMR | TOPOLOGY_MORPHING_SPEC | No physical route/firewall mutation in baseline; preserve control path | Fault injection at every stage; rollback and recovery path verification | PARTIAL |
| DTF-01 | Dynamic Topology Fingerprint, safe storage and reuse | Topology Fingerprint | TOPOLOGY_FINGERPRINT_SPEC, TOPOLOGY_SPEC | No secrets; hash not treated as reconstruction; fresh auth/policy | Secret scan, version migration, stale/revoked dependency and reconstruction tests | PARTIAL |
| CF-01 | Communication Fingerprint and context-based reconstruction | Fingerprint | FINGERPRINT_SPEC | No secrets, tokens, session keys or sensitive payload | Secret scanning, provenance validation and revalidation tests | PARTIAL |
| JIT-01 | JIT synthesis limited to validated profiles/adapters | JIT / ECR | JIT/ECR documentation; ECR crate boundary | No novel crypto, arbitrary native code or untrusted execution | Reject unregistered/invalid profile and dependency; deterministic composition tests | GAP |
| ECR-01 | Ephemeral runtime lifecycle, isolation, resource limits and cleanup | ECR | No complete dedicated ECR runtime contract found | Sandbox/capability/fs/network boundaries not concretely defined | Lifecycle, resource exhaustion, cleanup and escape-resistance tests | GAP |
| AOCS-01 | Operational knowledge indexing and progressive loading | AOCS | AOCS_SPEC, OPERASI.md, ADR-014 | Markdown is data; prompt injection treated as untrusted | Correct minimal retrieval; malicious instruction cannot grant authority | PARTIAL |
| PACK-01 | Feature Pack manifest, FITUR.md and immutable versions | AOCS / Feature Registry | FEATURE_PACK_AND_FITUR_SPEC, feature-pack schema | Discovery != trust; no auto-install; immutable version pinning | Schema validation, immutability, invalid pack and version conflict tests | PARTIAL |
| PACK-02 | Provenance, signatures, publisher trust and revocation | AOCS / Security | ADR-020, AOCS_SECURITY_ADDENDUM | Trust roots, signature algorithms, revocation and key rotation | Tampered, unsigned, revoked and unknown publisher packs fail closed | GAP |
| ADAPT-01 | Feature-provided adapter declaration and resolution | AOCS | ADR-020, FEATURE_PACK_AND_FITUR_SPEC | Declared/requested capability is not granted permission | Resolve exact compatible adapter; missing/ambiguous binding fails closed | PARTIAL |
| ADAPT-02 | Shared adapter lifecycle and DSR supervision | DSR | ADAPTER_LIFECYCLE_CONTRACT, DACT_SERVICE_RUNTIME_SPEC | No auto-load; explicit approval; bounded drain/unload | State-machine tests; invalid transitions; idempotent cleanup | PARTIAL |
| ADAPT-03 | Adapter isolation and resource enforcement | DSR / Runtime Boundary | DACT_SERVICE_RUNTIME_SPEC | Process/WASM/OS isolation and least privilege | Adversarial isolation and resource exhaustion tests | GAP |
| ADAPT-04 | Adapter authorization scope and revocation | Harness Policy / DSR | ADR-020, ADAPTER_LIFECYCLE_CONTRACT | Policy authoritative; revoke blocks new admissions | Revocation race tests; exact version/scope approval; in-flight drain tests | PARTIAL |
| SERVICE-01 | Native service, protocol adapter and external binding modes | DSR | DACT_SERVICE_RUNTIME_SPEC | External binding credentials scoped; adapter untrusted until approved | Mode-specific contract and interoperability tests | PARTIAL |
| SERVICE-02 | Protocol compatibility declaration and evidence | DSR / Test Harness | DACT_SERVICE_RUNTIME_SPEC | No false conformance claim; explicit compatibility level | Conformance evidence linked to exact adapter/version | PARTIAL |
| DFC-01 | Dynamic Feature Composition dependency graph and boundaries | AOCS / Orchestrator / Policy | ADR-019, FEATURE_PACK_AND_FITUR_SPEC | No privilege expansion; per-feature isolation and data-flow policy | Cycles/conflicts/partial failure/side-effect and privilege non-escalation tests | PARTIAL |
| AUDIT-01 | Audit, metrics, safe diagnostics and provenance | Harness / Audit subsystem | SRS, SECURITY_MODEL, FINGERPRINT_SPEC | Secret redaction, tamper/retention/access controls | Structured event schema tests, secret scans, retention and access tests | PARTIAL |
| OPS-01 | CLI/daemon lifecycle, configuration, portability and upgrades | Daemon / CLI | SAD, profiles, RELEASE_CHECKLIST | Safe defaults, config validation, least privilege, secure update | Windows/Linux build, config fuzzing, startup/shutdown and upgrade/rollback tests | PARTIAL |
| PERF-01 | Bounded resources and measurable performance | Runtime owners | SRS NFR, MANY_TO_MANY_SESSION_SPEC, TEST_PLAN | Hard caps for queues, memory, CPU, sockets, storage and retries | Reproducible benchmarks with thresholds and saturation tests | PARTIAL |

## 4. White Paper v0.5 additions — explicit audit

| White Paper section | Requirement | Owner | Contract | Security boundary | Acceptance evidence | Status |
|---|---|---|---|---|---|---|
| Ch. 25 / RSA-01 | Harness can initiate and accept connections | Harness | ROLE_SYMMETRY_SPEC | Deployment reachability and policy | Same Harness supports both roles where reachable | PARTIAL |
| Ch. 25 / RSA-02 | Initiator/responder distinct from requester/provider | Session Manager | ROLE_SYMMETRY_SPEC | Role assignment cannot elevate privilege | Cross-role and concurrent-session tests | PARTIAL |
| Ch. 26 / M2M-01 | Concurrent inbound/outbound sessions | Session Manager | MANY_TO_MANY_SESSION_SPEC | Quotas and resource bounds | Load test with independent N/M | PARTIAL |
| Ch. 26 / M2M-02 | Session contexts isolated | Session Manager | MANY_TO_MANY_SESSION_SPEC | Credentials, scope and state isolation | Cross-session adversarial isolation suite | PARTIAL |
| Ch. 27 / FEAT-01 | Feature-first extensibility | AOCS / DSR | FEATURE_PACK_AND_FITUR_SPEC | Core does not execute arbitrary feature code | Add feature through approved generic binding without service-specific Core branch | PARTIAL |
| Ch. 27 / FEAT-02 | FITUR.md is knowledge only | AOCS | FEATURE_PACK_AND_FITUR_SPEC | Cannot grant permissions or trigger privileged execution | Prompt-injection/authority negative tests | PARTIAL |
| Ch. 27 / FEAT-03 | Activation requires contract, runtime binding and policy authorization | AOCS / DSR / Policy | ADR-020, lifecycle contract | Three independent gates; no self-authorization | Negative tests for missing contract/binding/approval | PARTIAL |
| Ch. 28 / SRV-01 | Declare compatibility and provenance | DSR | DACT_SERVICE_RUNTIME_SPEC | No unsupported protocol conformance claim | Exact adapter-version conformance report | PARTIAL |
| Ch. 28 / DFC-01 | Composition preserves dependency/resource/security boundaries | AOCS / Orchestrator / Policy | ADR-019 | No silent privilege expansion; per-feature boundaries | Composition graph tests, failure isolation, privilege non-escalation | PARTIAL |

## 5. Cross-document inconsistencies

| Finding | Severity | Evidence | Required correction |
|---|---|---|---|
| AUD-01 — SRS stale baseline | High | `SRS.md` title says PoC v0.2.0 and omits White Paper Ch. 25–29 requirements | Create SRS v0.5.1 baseline with original FR/NFR retained and new requirements added |
| AUD-02 — Incomplete traceability | Critical | `TRACEABILITY_MATRIX_v0.5.md` has only 12 rows and no full FR/NFR mapping | Replace/extend with the comprehensive matrix and one-to-one acceptance IDs |
| AUD-03 — Version drift | High | SAD, SRS, TEST_PLAN and PROTOCOL specs retain v0.2 labels; AOCS spec says scaffold v0.3 | Normalize document versions and declare authoritative baseline in index |
| AUD-04 — Security reference mismatch | High | Traceability references `SECURITY_ARCHITECTURE.md`, which is absent; actual files are `SECURITY_MODEL.md` and `AOCS_SECURITY_ADDENDUM.md` | Correct references; create a canonical security architecture index |
| AUD-05 — Adapter artifact trust undefined | Critical | ADR-020 requires provenance/integrity but no concrete signing/trust-root/key-rotation contract | Resolve signing format, trust root, key rotation, revocation and offline behavior before remote pack distribution |
| AUD-06 — Runtime isolation not enforceable yet | Critical | DSR contract lists isolation hooks; no process/WASM/OS enforcement design or evidence | Select initial adapter execution mode; baseline should use deployment-registered trusted adapters only |
| AUD-07 — ECR/JIT contract gap | High | ECR crate exists but no complete lifecycle/API/resource/sandbox acceptance contract | Specify ECR artifact model, validation, resource limits, isolation, termination and cleanup |
| AUD-08 — Wire/stream protocol underspecified | High | PROTOCOL_SPEC is draft; STREAMING.md is operational guidance, not a normative stream contract | Freeze envelope/framing, stream IDs, ordering, flow control, cancellation, error and version semantics |
| AUD-09 — Identity provisioning gap | Critical | Handshake delegates TLS/mTLS but trust-root provisioning, identity lifecycle and revocation are left to later design | Define enrollment, identity binding, trust anchors, rotation, revocation and resumption rules |
| AUD-10 — Topology consensus safety incomplete | High | TCE spec says quorum explicit but lacks selected algorithm, membership change protocol and partition/split-brain rules | Keep coordinator-only simulated PoC until controlled quorum design and threat model are approved |
| AUD-11 — Acceptance criteria not measurable | High | Some criteria say “test isolation” or “verify performance” without thresholds or fixtures | Add quantitative thresholds, test topology, environment and evidence artifact requirements in Phase 1 |
| AUD-12 — Legacy Waterfall phase series ambiguous | Medium | Both PHASE_01..07 and PHASE_1..7 remain present | Mark legacy files prominently or move them under archive; canonical series only |
| AUD-13 — Feature manifest/schema drift | High | Feature Pack spec, JSON schema and sample packs require field-by-field conformance audit | Define one normative schema/version and validate all packs against it |
| AUD-14 — No explicit risk classification/approval binding | High | White Paper requires approval for high-risk operations but no common risk taxonomy/approval object | Define risk classes and approval binding to pack digest, adapter digest, scope, parameters and expiry |
| AUD-15 — Service endpoint identity missing | High | White Paper Ch. 29 asks service identity, endpoint advertisement and version negotiation as open question | Define service identity, endpoint ownership, exposure policy and service-contract negotiation |

## 6. Security boundary review

The following invariants are correctly established in the architecture but still require enforceable contracts/tests:

1. **Discovery is not trust** — discovery creates only an unverified candidate.
2. **Validation is not authorization** — successful schema/provenance/compatibility validation does not permit activation.
3. **Policy is authoritative** — model, AOCS, Feature Pack and adapter cannot grant permissions.
4. **No automatic remote installation or activation** — remote distribution remains gated.
5. **No arbitrary native code in baseline** — adapter runtime must not interpret pack metadata as executable authority.
6. **No secret persistence in CF/DTF/logs** — secrets must be referenced through a secure secret mechanism.
7. **Session isolation** — credentials, authorization scope, stream state and resource budgets are per session.
8. **Topology safety** — consensus commit is distinct from authorization, graph validation and deployment.
9. **Fail closed** — malformed, stale, revoked, unsupported or unauthorized artifacts are rejected.
10. **Bounded execution** — all peer-controlled sizes, queues, retries, concurrency and resource use require explicit caps.

Important distinction: documentation that states an invariant is not proof that a runtime enforces it.

## 7. Phase 1 blockers and required decisions

The following decisions must be resolved or explicitly bounded before Phase 1 approval:

| Decision ID | Decision required | Recommended Phase 1 baseline |
|---|---|---|
| D-01 | Initial secure transport | Select one concrete TLS 1.3/mTLS or QUIC/TLS 1.3 library/adapter after compatibility review; no custom crypto |
| D-02 | Identity enrollment and trust roots | Operator-provisioned identities and trust roots for controlled LAN PoC |
| D-03 | Discovery signature/privacy | Minimize beacon fields; define authenticity/replay model and IPv4/IPv6 scope |
| D-04 | Wire envelope and streaming | Freeze a minimal versioned envelope and one initial stream semantic profile |
| D-05 | Topology consensus | Single deterministic coordinator for initial PoC; no BFT claim |
| D-06 | Topology mutation | Overlay-only; no OS firewall/router/physical route mutation |
| D-07 | JIT/ECR execution | Compose only pre-registered, trusted, reviewed profiles/adapters; no arbitrary code |
| D-08 | Feature Pack trust | Local operator-installed packs only; no remote distribution/auto-install |
| D-09 | Adapter execution | Deployment-registered native adapters only for first PoC; no pack-bundled executable code |
| D-10 | Isolation mechanism | Process isolation or WASM selection deferred to detailed design; do not claim sandbox guarantees before proof |
| D-11 | Policy and approvals | Deterministic policy; high-risk actions proposal-only/operator-approved |
| D-12 | Quantitative acceptance thresholds | Set thresholds per environment and test profile before implementation |
| D-13 | Service identity | Define service instance ID, owner Harness ID, endpoint, contract version and exposure policy |
| D-14 | Retention and revocation | Define audit/CF/DTF retention, deletion, revocation propagation and offline behavior |

## 8. Phase 1 exit criteria

Phase 1 may be submitted for approval only after:
- [ ] SRS is updated to the White Paper v0.5 baseline and all in-scope requirements have unique IDs.
- [ ] Every in-scope requirement maps to one accountable owner, one normative contract and at least one acceptance test.
- [ ] Every requirement has explicit security/privacy/resource constraints or a documented rationale for none.
- [ ] All GAP items above are either resolved or formally deferred with risk owner, rationale and phase gate.
- [ ] Initial PoC scope is explicit (LAN, controlled trust roots, overlay-only, coordinator consensus, deterministic core).
- [ ] Wire protocol, identity, session, streaming and ECR boundaries are sufficiently specified for detailed design.
- [ ] Quantitative acceptance thresholds and test environment are defined.
- [ ] Conflicting/stale documents are normalized and one canonical baseline is declared.
- [ ] Requirements are reviewed and signed off by the project owner.

## 9. Audit conclusion

**The architecture is directionally coherent, but requirements traceability is not yet complete enough to approve Phase 1.**
The highest-risk gaps are identity/trust provisioning, wire/stream protocol semantics, ECR/JIT execution boundaries,
adapter artifact trust and isolation, and end-to-end acceptance evidence.

Recommended next action: produce a requirements-baseline revision (SRS v0.5.1) and an issue-closed traceability
matrix before authorizing Phase 1. Until then, v0.5.0 remains a useful architecture scaffold, not an implementation-ready
specification baseline.
