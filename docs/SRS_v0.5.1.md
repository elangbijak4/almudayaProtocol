# Software Requirements Specification — DACT PoC v0.5.1

- Status: **Requirements baseline candidate — pending project-owner sign-off**
- Supersedes: `docs/SRS.md` (v0.2.0)
- Architecture baseline: DACT White Paper English Publication Edition v0.5
- Scaffold baseline: v0.5.0
- Date: 2026-11-29

## 1. Purpose and normative language

This SRS defines the testable requirements for the staged DACT Proof of Concept. MUST indicates a
mandatory requirement for the declared PoC scope; SHOULD indicates a recommended capability that
may be deferred with a recorded rationale; MAY indicates an optional capability. A stub, placeholder,
document or crate boundary is not evidence of implementation.

## 2. Product scope and system boundary

DACT is an agentic coordination and communication architecture layered over established network
transports. It does not replace TCP/IP, UDP, QUIC, TLS or established application protocols.

The Agent Harness is the endpoint runtime, not the intelligence model. DACT separates:
- Control plane: discovery, identity, negotiation, planning, policy, topology coordination,
  capability management, lifecycle and observability.
- Data plane: transport, framing, serialization, integrity, optional compression and payload transfer.
- Intelligence abstraction: optional cloud/local/multimodal/rule/hybrid advisory backends.
- AOCS: operational knowledge and Feature Pack lifecycle coordination.
- DSR/ECR: controlled runtime boundaries for approved service adapters and ephemeral profiles.

The initial PoC is deliberately constrained to a controlled LAN and operator-managed trust roots.
The detailed limits in Section 4 are normative for this baseline.

## 3. Actors and external systems

| Actor | Responsibility |
|---|---|
| Agent Harness | Identity, lifecycle, sessions, policy integration and deterministic execution |
| Peer Harness | Authenticated remote endpoint |
| Operator | Provisions identities/trust roots, configures scope and approves high-risk actions |
| Policy Engine | Deterministic authorization and constraints |
| Discovery Adapter | Scoped LAN discovery |
| Secure Transport Adapter | Established authenticated transport implementation |
| Intelligence Backend | Optional advisory inference/analysis |
| AOCS | Feature knowledge, manifest and dependency lifecycle |
| DSR | Approved service adapter lifecycle and dispatch boundary |
| ECR | Bounded ephemeral profile execution boundary |
| Topology Coordinator | Deterministic coordinator for initial topology proposal/commit workflow |
| MCP Server/Client | Authorized tool integration boundary |

## 4. Initial PoC scope and explicit exclusions

### 4.1 In scope
- Model-independent Harness with deterministic operation.
- Controlled-LAN discovery and peer directory.
- Operator-provisioned identity and authenticated unicast sessions.
- Deterministic handshake, capability negotiation and session lifecycle.
- Versioned message envelope and one selected transport/stream profile.
- Role-symmetric connector/listener behavior where network reachability permits.
- Bounded many-to-many session management and isolation.
- Read-only and proposal MCP tools.
- Logical overlay topology model, deterministic coordinator, selection and staged morphing.
- Non-secret CF/DTF metadata and revalidation.
- AOCS progressive knowledge loading and local Feature Pack validation.
- Deployment-registered, operator-approved adapter references; no pack-bundled executable.
- CLI/daemon, structured audit events, metrics and bounded resources.

### 4.2 Out of scope for initial PoC
- Internet-wide discovery, arbitrary scanning, packet sniffing or unauthorized network operations.
- Custom cryptographic primitives or a new secure transport protocol.
- BFT consensus claims or decentralized production consensus.
- Physical router, firewall or operating-system route mutation.
- Production anonymity, Tor replacement or VPN-equivalent guarantees.
- Remote Feature Pack installation, third-party publisher marketplace or automatic updates.
- Pack-bundled arbitrary native code, dynamic untrusted native loading or production WASM sandbox claims.
- MCP mutation tools and privileged network changes.
- Production service protocol conformance without version-specific evidence.
- WAN/adversarial multi-administrator deployment before a new threat model and review.

## 5. Architecture constraints and security invariants

1. Discovery is not trust; a beacon creates only an unverified candidate.
2. Validation is not authorization; policy approval is a separate gate.
3. The Harness identity is independent of the model/backend.
4. Model output, MCP output, peer advertisements, metrics and Markdown are untrusted input.
5. The policy engine is authoritative; models, packs, adapters and AOCS cannot self-authorize.
6. No protected payload is transferred before authenticated session establishment and policy checks.
7. No LLM inference is required in packet/payload fast path.
8. All peer-controlled sizes, queues, retries, timeouts and concurrency are bounded.
9. Secrets, credentials, private/session keys and sensitive payloads are excluded from logs, CF and DTF.
10. Initial topology changes are overlay-only and staged with verification/rollback.
11. No remote Feature Pack is automatically installed or activated.
12. Initial adapter execution is limited to deployment-registered and operator-approved implementations.
13. A capability request is not a capability grant.
14. Revocation blocks new work and cannot be bypassed by retry, restart or cached fingerprints.
15. Fail closed for malformed, stale, incompatible, unauthorized or revoked security-critical state.

## 6. Functional requirements

The authoritative atomic requirement list is maintained in `SRS_REQUIREMENTS_v0.5.1.csv` and
`TRACEABILITY_MATRIX_v0.5.1.csv`. The 59 requirements are grouped as follows:

| Group | IDs | Scope |
|---|---|---|
| Core Harness | CORE-001..005 | Identity, deterministic operation, plane separation and role symmetry |
| Discovery | DISC-001..004 | Scope, bounded beacon, replay/rate limiting and unverified candidate |
| Peer Directory | PEER-001..002 | Peer metadata, lease, stale/revoked handling |
| Identity & transport | AUTH-001..003 | Enrollment, trust roots, established secure transport, rotation/revocation |
| Handshake & negotiation | HS-001..002; NEG-001..002 | State machine, transcript binding and deterministic negotiation |
| Session & concurrency | SESS-001..002; M2M-001..003 | Lifecycle, N/M sessions, isolation, quotas and backpressure |
| Data/stream | DATA-001..002; STREAM-001 | Envelope, framing, serialization and stream semantics |
| MCP & intelligence | MCP-001..002; INTEL-001 | Tool classes, untrusted outputs and backend abstraction |
| Network/topology | NET-001; TOPO-001; TCE-001; TSE-001; TMR-001..002 | Evidence, graph, coordinator, selection, morphing and rollback |
| Fingerprints | DTF-001..002 | Non-secret DTF and revalidation |
| JIT/ECR | JIT-001; ECR-001..002 | Validated composition, lifecycle and resource boundary |
| AOCS/Feature Packs | AOCS-001; PACK-001..003 | Knowledge, schema, local pack trust and versioning |
| Adapter/DSR | ADAPT-001..005; SERVICE-001..002 | Adapter binding, authorization, lifecycle, service identity and compatibility |
| Composition | DFC-001..002 | Dependency graph, data flow and failure semantics |
| Operations/quality | AUD-001; OPS-001; PORT-001; PERF-001; PRIV-001; REC-001 | Audit, configuration, portability, performance, privacy and recovery |

Every requirement has exactly one accountable owner, one primary contract, a security boundary and
an observable acceptance statement in the companion traceability matrix.



## 6.1 Legacy SRS crosswalk

All original SRS v0.2.0 functional requirements are retained and decomposed as follows:
- FR-001 → CORE-001; FR-002 → CORE-002; FR-003 → DISC-001.
- FR-004 → DISC-002, DISC-003; FR-005 → DISC-004.
- FR-006 → PEER-001; FR-007 → PEER-002.
- FR-008 → HS-001; FR-009 → AUTH-001, AUTH-002, HS-002.
- FR-010 → NEG-001, NEG-002; FR-011 → SESS-001; FR-012 → SESS-002.
- FR-013/014 → TOPO-001; FR-015/016/017 → TCE-001 plus AUTH-001.
- FR-018 → TSE-001; FR-019/020 → DTF-001/002.
- FR-021/022 → TMR-001/002; FR-023 → AUD-001; FR-024 → MCP-001/002.
- FR-025 → JIT-001 and ECR-001/002; FR-026 → AUD-001/PERF-001.
- FR-027 → INTEL-001; FR-028 → DTF-001/002 and AUD-001.

Original non-functional requirements:
- NFR-001 → AUTH-001/002, HS-001/002, NEG-001/002, ADAPT-002/005.
- NFR-002 → CORE-002; NFR-003 → CORE-003.
- NFR-004 → DISC-002/003, M2M-003, DATA-001/002, ECR-002.
- NFR-005 → AUD-001; NFR-006 → PORT-001; NFR-007 → all modular owner/contract boundaries.
- NFR-008 → PACK-002, DTF-001, DATA-001; NFR-009 → PRIV-001.
- NFR-010 → TMR-002 and REC-001; NFR-011 → NEG-001 and DATA-001.
- NFR-012 → M2M-003, ECR-002 and PERF-001.

The crosswalk is maintained alongside the atomic matrix; any future FR/NFR change must update both.

## 7. Non-functional requirements

- NFR-SEC: fail closed for authentication, authorization, schema, version, provenance and integrity failures.
- NFR-DET: core communication must function without inference services.
- NFR-LAT: no synchronous model invocation in packet/payload processing.
- NFR-BOUND: bounded message sizes, queues, retries, timers, sessions, CPU, memory, sockets and storage.
- NFR-OBS: structured, correlated and secret-safe lifecycle/audit events.
- NFR-PORT: initial implementation target is declared and tested per release; Windows/Linux portability
  is not claimed until the build matrix passes.
- NFR-MAINT: modular Rust crates with versioned interfaces and documented ownership.
- NFR-REPRO: pinned schemas, profiles, dependencies, fixtures and build metadata.
- NFR-PRIV: no secrets or private payloads in logs, fingerprints, metrics or audit exports.
- NFR-REC: staged topology/adapter/session lifecycle and bounded rollback/recovery.
- NFR-INTEROP: explicit version negotiation and unsupported-version behavior.
- NFR-RESOURCE: configured limits are enforced at runtime boundaries, not merely declared in manifests.

## 8. Initial acceptance profile

These are baseline test-profile values, not universal performance claims. They may be adjusted only
through a versioned requirement change with rationale and test evidence.

| Parameter | Initial acceptance profile |
|---|---:|
| Test environment | Isolated, operator-controlled LAN; 2–10 Harness instances |
| Concurrent sessions | At least 20 total sessions per test Harness, with independent inbound/outbound counts |
| Session cardinality test | N=3/M=5 and N=5/M=2 |
| Beacon encoded size | Maximum 1200 bytes |
| Per-session application queue | Maximum 256 queued items; configurable |
| Handshake timeout | 5 seconds per attempt; configurable |
| Handshake retry | Maximum 2 retries; configurable |
| Session idle timeout | 60 seconds in baseline test profile; configurable |
| Unauthorized action success | 0 accepted operations in negative test suite |
| Secret leakage | 0 canary secrets found in logs/CF/DTF/metrics/audit exports |
| Invalid schema/version handling | 100% of defined negative fixtures rejected |
| Resource saturation | No unbounded queue or uncontrolled memory growth; configured caps respected |
| Performance reporting | p50/p95/p99 latency, throughput, CPU, memory and environment recorded; no superiority claim |

The selected secure transport and its cryptographic parameters must be pinned in the implementation
profile after dependency/security review. The SRS does not mandate a custom cipher suite.

## 9. Verification approach

- Unit tests: parsers, schemas, state machines, policy predicates and lifecycle transitions.
- Property/model tests: negotiation safety, graph constraints, state transitions and privilege non-escalation.
- Integration tests: discovery, authenticated handshake, sessions, streams and overlay lifecycle.
- Negative/security tests: malformed input, replay, downgrade, unknown identity, revocation, prompt injection,
  resource exhaustion, cross-session isolation and secret leakage.
- Interoperability tests: selected transport and service adapter versions only.
- Performance tests: reproducible workload and environment; report distributions and resource bounds.
- Audit: evidence artifacts linked to requirement IDs and exact software/profile versions.

## 10. Requirement change control

Any change to a MUST requirement, scope, trust boundary, cryptographic dependency, adapter execution
model, topology mutation authority or acceptance threshold requires:
1. requirement ID and rationale;
2. impact analysis across owner, contract, security and tests;
3. updated traceability;
4. ADR where architecture changes;
5. review and explicit project-owner approval.

## 11. Known limitations and phase gates

This SRS is a requirements baseline candidate, not proof of implementation. Runtime isolation,
cryptographic integration, protocol interoperability, performance and security must be demonstrated
in later phases. Phase 1 approval is a separate gate after review of this SRS, traceability and ADR closure.
