# White Paper v0.5 to Scaffold Traceability Matrix

| Requirement area | White Paper chapters | Specification | Crate boundary | Evidence planned |
|---|---:|---|---|---|
| Harness role symmetry | 25 | ROLE_SYMMETRY_SPEC | dact-harness, dact-core | connector/listener and role-context tests |
| Many-to-many sessions | 26 | MANY_TO_MANY_SESSION_SPEC | dact-session-manager | concurrency, isolation, quota, backpressure tests |
| AOCS progressive loading | 23–24, 27 | AOCS_SPEC, FEATURE_PACK_AND_FITUR_SPEC | dact-aocs | progressive-load and dependency tests |
| FITUR.md Feature Packs | 27 | FEATURE_PACK_AND_FITUR_SPEC | dact-aocs | manifest/schema/provenance tests |
| Service emulation | 28 | DACT_SERVICE_RUNTIME_SPEC | dact-service-runtime | adapter conformance and lifecycle tests |
| Dynamic feature composition | 28–29 | FEATURE_PACK_AND_FITUR_SPEC, DACT_SERVICE_RUNTIME_SPEC | dact-aocs, dact-service-runtime | dependency graph and failure containment |
| Topology and DTF | 22 | existing topology specs | topology crates | consensus, manifest and morphing tests |
| Security/governance | 10, 23, 27–29 | SECURITY_MODEL, AOCS_SECURITY_ADDENDUM | policy, security, aocs | authorization and supply-chain tests |

This matrix records planned ownership and test evidence. It does not imply implementation completion.
