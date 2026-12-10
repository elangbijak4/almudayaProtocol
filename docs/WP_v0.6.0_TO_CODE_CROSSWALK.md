# Crosswalk: DACT White Paper v0.6.0 & Conceptual Manuscript ↔ `v0.6.0-poc` Codebase

This document provides the authoritative terminology, schema, and scope mapping between:
- **White Paper v0.6.0:** `reference/DACT_White_Paper_v0.6.0_English_Edition.pdf` (Revised Conceptual and Technical Architecture, 10 December 2026)
- **Conceptual Academic Manuscript:** *"DACT: An Agent-Harness-Driven Dynamic Communication Architecture with One Handshake, Multi-Consensus, and Just-in-Time Topology Adaptation"*
- **Implemented PoC Codebase & Schemas:** `v0.6.0-poc` (`crates/`, `schemas/protocol/dact-envelope-v0.6.schema.json`, `schemas/protocol/topology-manifest-v0.6.schema.json`)

---

## 1. Wire-Level & Schema Terminology Mapping

| Concept / Symbol in WP v0.6.0 & Manuscript | Canonical `v0.6.0-poc` Implementation | Notes & Rationale |
|---|---|---|
| `SESSION_COMMIT` (WP App. A.3) | `SESSION_ESTABLISHED` (`MessageType::SessionEstablished` in `dact-protocol`, `dact-envelope-v0.6.schema.json`) | Both initiator and responder verify `session_id`, `baseline_contract_hash`, and `negotiated_capabilities` symmetrically (`dact-harness`). |
| `SESSION_CLOSE` (WP App. A.3) | `CLOSE` (`MessageType::Close`) | Terminates active session state and clears bounded per-session queues (`SessionManager::close_session`). |
| `COUNTER_PROPOSAL` (WP App. A.3) & `VoteDecision::COUNTER_PROPOSE` (WP §5.2) | `TOPOLOGY_COUNTER_PROPOSE` (`MessageType::TopologyCounterPropose`) + standalone `CounterProposal` struct (`dact-topology-consensus`) | `VoteDecision` encodes `Approve` / `Reject` only; counter-proposals use the dedicated `CounterProposal` message type so votes and alternative manifests remain cleanly typed. Both enforce TLS peer identity binding and time bounds. |
| `URGENT` urgency class (WP §5.1, Alg. 1) | `ProposalUrgency::EmergencyShared` & `MessageType::EmergencySharedPropose` | Distinguishes shared emergency topology proposals (`EmergencySharedPropose`) from local-only pre-authorized actions (`LocalActionKind` / `MessageType::EmergencyLocalAction`). |
| Envelope `sender identity` (WP §9.4) | Derived cryptographically from verified mTLS 1.3 leaf certificate (`PeerIdentity.harness_id` via `urn:dact:agent:<UUID>` URI SAN) | `dact-envelope-v0.6.schema.json` enforces `additionalProperties: false` and intentionally omits an unauthenticated `sender_id` envelope header to prevent peer spoofing; `vote.voter_id` and `cp.proposer_id` are verified against the TLS-authenticated `peer_id`. |
| `STATUS` message family (WP App. A.3) | Local CLI `dact-cli status`; wire health/control uses `PING`, `PONG`, `ERROR`, plus `TOPOLOGY_RESYNC` and `EMERGENCY_LOCAL_ACTION` | Operator status inspection is local-only (`dact-cli`); wire control frames follow `dact-envelope-v0.6.schema.json`. |
| Extended conceptual manifest/proposal fields (`declared intent`, `validity`, `electorate_snapshot_id`, `required capabilities`, `adapter_refs`) | Compact PoC structures: `TopologyManifest` (`topology_id`, `schema_version`, `epoch`, `session_id`, `membership_version`, `members`, `edges`, `policy_refs`, `provenance`, `manifest_hash`) and `TopologyProposal` (`snapshot` with `membership_version` + `members`) | Bounded PoC simplification preserving canonical SHA-256 hashing (`compute_canonical_hash`) and `deny_unknown_fields` strictness. |
| Session tuple notation: WP §3.2 $S=(sid, M_0, C_0, e_0, \Pi, \tau)$ vs. Manuscript §3.1 $S=(sid, M_0, C_0, e_0, \Pi)$ | Each admitted session (`SessionRecord` + `DactConnection` + isolated `TopologyRuntime`) binds `session_id`, authenticated membership/peer identity, `baseline_contract_hash`, `active_epoch`, `PolicyEngine` reference, and mTLS 1.3 transport stream $\tau$. | Matches the full 6-tuple semantics including explicit transport context $\tau$ (WP §3.2). |

---

## 2. Verification & Evaluation Scope Boundary (`v0.6.0-poc` Pass 2 vs. WP §15.2 / Manuscript §4.4)

### Covered in Current `v0.6.0-poc` (Pass 1 + Pass 2)
- **Transport & Identity (`B-01`–`B-05`, WP §9–10):** TCP + TLS 1.3 mTLS (`rustls` + `tokio-rustls` + `aws-lc-rs`), ALPN `dact/0.5`, single `urn:dact:agent:<UUID>` URI SAN + dual EKU, fail-closed CRL freshness, disabled TLS 1.3 session resumption/tickets, 4-byte BE prefix + strict JSON parser (1 MiB cap, depth 32, duplicate-key rejection).
- **One Handshake, Multi-Consensus & Isolation (`B-06`–`B-10`, WP §4–6):** One initial handshake per session, repeated consensus rounds (`epochs 0 -> 1 -> 2 -> 3`) without re-handshake, frozen membership snapshots, strict-majority quorum `floor(N/2)+1`, wire `TOPOLOGY_COUNTER_PROPOSE` (TLS identity binding, `counter_deadline_ms` enforcement, non-blocking quorum commit), strict coordinator/hash/epoch/quorum verification on `TOPOLOGY_COMMIT`, separate `EmergencyLocalAction` vs. `EmergencySharedPropose`, staged overlay morphing + rollback (`TopologyRuntime`), and per-session/per-group runtime isolation (`consensus_groups`, `topology_runtimes`).
- **Intelligence-Optional Advisory Gate (`B-11`, WP §7):** Zero-LLM `DeterministicTopologyPlanner` offline baseline (`AI-3`) and opt-in NVIDIA NIM `OptionalModelAdvisor` prompt-injection boundary evaluation (`AI-1`, `AI-2`) integrated with Rust `dact-cli validate-manifest`.

### Explicitly Deferred Beyond `v0.6.0-poc` Pass 2
- **UDP Multicast Discovery (`WP §2.2, §9.1, §15.2 step 2`):** `crates/dact-discovery` remains a deferred stub; E2E integration tests use configured loopback TCP endpoints (`127.0.0.1:0`).
- **Comparative Multi-Baseline Benchmarks (`Manuscript §4.4 E1–E5`):** Current verification covers 3-peer loopback functional/security/E2E integration (`e2e_poc.rs`, `security_remediation.rs`, `mtls_security.rs`) and `AI-1`–`AI-3`; comparative 5-baseline experiments across 3, 5, 9, and 15 peers with latency/loss/churn distributions remain future experimental work.
- **Continuous Parser Fuzzing (`G4-05`) & Full CSR Enrollment Tooling (`G4-04`):** Boundary unit tests (16 cases) and CLI negative checks are verified; continuous `cargo-fuzz` and operator CSR issuance/rotation CLI tooling remain deferred.
- **13 Deferred Scaffold Crates (`WP §11` / `SCOPE_FREEZE.md`):** `dact-aocs`, `dact-service-runtime`, `dact-discovery`, `dact-ecr`, `dact-fingerprint`, `dact-jit`, `dact-mcp`, `dact-negotiation`, `dact-overlay`, `dact-storage`, `dact-daemon`, `dact-topology-fingerprint`, and `dact-topology-selection` remain architectural scaffolds.
