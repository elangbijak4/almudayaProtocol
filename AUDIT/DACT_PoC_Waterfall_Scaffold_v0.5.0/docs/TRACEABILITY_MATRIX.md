# Requirements Traceability Matrix

| Requirement group | Primary specification | Main crates | Test evidence |
|---|---|---|---|
| Identity / Harness | SRS, SAD | core, harness, security | identity and lifecycle tests |
| Intelligence abstraction | SRS, SAD | intelligence, intelligence-rule | backend contract tests |
| Discovery / Presence | DISCOVERY_SPEC | discovery | beacon, lease, LAN integration |
| Peer Directory | PEER_DIRECTORY_SPEC | peer-directory | state/expiry/poisoning tests |
| Handshake / Session | HANDSHAKE_SPEC | handshake, protocol, security | state-machine and mutual-auth tests |
| Data transport | SAD, PROTOCOL_SPEC | network, overlay, security | integrity/throughput tests |
| Topology model | TOPOLOGY_SPEC | topology-model | graph and manifest tests |
| Consensus | TOPOLOGY_CONSENSUS_SPEC | topology-consensus | quorum/epoch/partition tests |
| Selection | TOPOLOGY_SELECTION_SPEC | topology-selection, policy | constraints and determinism tests |
| DTF | TOPOLOGY_FINGERPRINT_SPEC | topology-fingerprint, storage | migration/reconstruction tests |
| Morphing | TOPOLOGY_MORPHING_SPEC | topology-runtime, overlay | staged transition/rollback tests |
| JIT / ECR | TDD, SECURITY_MODEL | jit, ecr | sandbox/profile validation tests |
| MCP | MCP_SPEC | mcp, policy | allowlist and authorization tests |
| Operations | TEST_PLAN, SAD | cli, daemon | system tests and audit reports |

Update this matrix whenever requirements, interfaces, tests or crate ownership change.


## v0.5 architecture extensions
| Requirement group | Primary specification | Main crates | Planned test evidence |
|---|---|---|---|
| Role symmetry | ROLE_SYMMETRY_SPEC | harness, core | connector/listener and contextual role tests |
| Many-to-many sessions | MANY_TO_MANY_SESSION_SPEC | session-manager | concurrency, isolation, quota and backpressure |
| FITUR Feature Packs | FEATURE_PACK_AND_FITUR_SPEC | aocs | manifest, provenance and progressive-load tests |
| Service emulation | DACT_SERVICE_RUNTIME_SPEC | service-runtime | adapter conformance and lifecycle tests |
| Feature composition | FEATURE_PACK_AND_FITUR_SPEC, DACT_SERVICE_RUNTIME_SPEC | aocs, service-runtime | dependency graph and failure-containment tests |
