# Software Requirements Specification (SRS) — DACT PoC v0.2.0

## 1. Purpose

Specify a testable, staged proof of concept for agent discovery, authenticated communication, and consensus-driven dynamic overlay topology.

## 2. Scope

### In scope for the complete PoC roadmap
- Agent Harness and deterministic baseline operation.
- Configurable LAN discovery using UDP multicast; IPv4 broadcast as optional adapter.
- Peer Directory with leases and lifecycle status.
- Mutual peer authentication via established secure transport adapter.
- Deterministic handshake state machine.
- Capability and communication-profile negotiation.
- Versioned topology manifest and graph validation.
- Topology proposal/evaluation/consensus interface.
- Topology selection under intent and policy constraints.
- DTF storage, history, validation and reconstruction.
- Staged overlay topology morphing with verification and rollback.
- CLI/daemon, structured logs, metrics and audit events.

### Explicitly out of scope for initial PoC
- Public Internet-wide broadcast discovery.
- Arbitrary network scanning or packet sniffing.
- Production-grade anonymity or a Tor replacement.
- A new cryptographic protocol or primitive.
- Autonomous firewall/router/physical route changes.
- Unrestricted remote shell or MCP mutation tools.
- Arbitrary generated native code execution.
- Claims of Byzantine fault tolerance before protocol selection and validation.
- Production deployment without a separate security review.

## 3. Actors

- Agent Harness: endpoint runtime.
- Peer Agent: another harness.
- Operator/User: configures scope, intent, trust roots and approval policy.
- Intelligence Backend: optional advisory reasoning service.
- Policy Engine: deterministic authorization and constraints.
- Discovery Adapter: network-scoped peer discovery.
- Secure Transport Adapter: authenticated unicast channel.
- Topology Coordinator: orchestrates topology lifecycle.

## 4. Functional requirements

| ID | Requirement | Priority |
|---|---|---|
| FR-001 | Harness has stable agent identity independent of intelligence model | Must |
| FR-002 | Harness supports deterministic operation without LLM | Must |
| FR-003 | Discovery scope/interface/group/port are configurable | Must |
| FR-004 | Discovery beacons are bounded, versioned, rate-limited and replay-aware | Must |
| FR-005 | Beacon reception creates an unverified peer candidate only | Must |
| FR-006 | Peer Directory tracks endpoint candidates, lease, status and provenance | Must |
| FR-007 | Expired peers become stale and are removed/retained according to policy | Must |
| FR-008 | Handshake implements explicit states and bounded timeouts | Must |
| FR-009 | Peer identity is authenticated before protected payload transfer | Must |
| FR-010 | Capability exchange and profile negotiation are schema-validated | Must |
| FR-011 | Session becomes ESTABLISHED only after both sides validate and READY | Must |
| FR-012 | Session supports graceful close, timeout close and cleanup | Must |
| FR-013 | Topology is represented as a versioned graph manifest | Must |
| FR-014 | Graph validator checks membership, edges, constraints and policy | Must |
| FR-015 | Topology proposal is separate from consensus commit | Must |
| FR-016 | Consensus membership, quorum and epoch rules are explicit/configurable | Must |
| FR-017 | Trust validation and topology authorization are separate from consensus | Must |
| FR-018 | TSE ranks only candidates satisfying hard policy constraints | Must |
| FR-019 | DTF stores versioned non-secret manifest and provenance | Must |
| FR-020 | DTF reuse triggers fresh compatibility, identity and policy validation | Must |
| FR-021 | TMR applies overlay changes in stages and verifies target state | Must |
| FR-022 | TMR supports abort and rollback on failed validation/health check | Must |
| FR-023 | Every topology commit/morphing action produces an audit event | Must |
| FR-024 | MCP tools are allowlisted and separated read/propose/mutate | Must |
| FR-025 | JIT initially composes validated profiles/adapters only | Must |
| FR-026 | Runtime exposes metrics and structured diagnostics | Should |
| FR-027 | Cloud/local/rule intelligence providers are replaceable | Should |
| FR-028 | Fingerprint history supports comparison and supersession links | Should |

## 5. Non-functional requirements

- NFR-001 Security: fail closed on authentication, policy, version or manifest validation failure.
- NFR-002 Availability: core communication must not require a model backend.
- NFR-003 Performance: no model inference on packet/data fast path.
- NFR-004 Boundedness: enforce maximum beacon size, message size, queues, retries and timeouts.
- NFR-005 Observability: structured logs, metrics and auditable topology transitions.
- NFR-006 Portability: stable Rust; target Windows and Linux after LAN PoC.
- NFR-007 Maintainability: modular crates and documented interfaces.
- NFR-008 Reproducibility: versioned profiles, schemas, test fixtures and build metadata.
- NFR-009 Privacy: no secrets or sensitive payloads in logs/fingerprints.
- NFR-010 Recoverability: staged deployment and rollback.
- NFR-011 Interoperability: version negotiation and explicit unsupported-version behavior.
- NFR-012 Resource limits: bounded CPU, memory, sockets, task counts and storage.

## 6. Acceptance criteria

Acceptance criteria are defined in `docs/TEST_PLAN.md` and each Waterfall phase. No requirement is considered implemented merely because a stub exists.
