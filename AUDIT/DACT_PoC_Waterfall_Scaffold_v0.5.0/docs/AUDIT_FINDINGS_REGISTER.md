# Requirements Audit Findings Register

| Finding | Severity | Category | Closure evidence | Proposed owner | Gate |
|---|---|---|---|---|---|
| AUD-01 SRS stale baseline | High | Requirements | SRS v0.5.1 includes full White Paper v0.5 scope | Requirements Lead / Architect | Phase 1 |
| AUD-02 Traceability incomplete | Critical | Traceability | All in-scope IDs map to owner, contract, security and acceptance | Systems Architect | Phase 1 |
| AUD-03 Version drift | High | Configuration | Canonical document version index and corrected headers | Configuration Manager | Phase 1 |
| AUD-04 Security reference mismatch | High | Documentation | Correct references and canonical security index | Security Architect | Phase 1 |
| AUD-05 Adapter artifact trust undefined | Critical | Supply chain | Trust-root/signature/revocation specification | Security Architect | Before remote packs |
| AUD-06 Runtime isolation not enforceable | Critical | Runtime security | Selected execution boundary and verified isolation design | Runtime/Security Lead | Before adapter execution |
| AUD-07 ECR/JIT contract gap | High | Runtime | ECR lifecycle/resource/security contract | Runtime Architect | Phase 1 |
| AUD-08 Wire/stream protocol gap | High | Protocol | Normative envelope and stream semantics | Protocol Lead | Phase 1 |
| AUD-09 Identity provisioning gap | Critical | Identity | Enrollment, trust roots, rotation, revocation contract | Security Lead | Phase 1 |
| AUD-10 Consensus safety incomplete | High | Distributed systems | Coordinator baseline and partition semantics | Topology Lead | Phase 1 |
| AUD-11 Acceptance criteria vague | High | Verification | Quantitative thresholds and reproducible fixtures | Test Lead | Phase 1 |
| AUD-12 Legacy phase ambiguity | Medium | Configuration | Legacy documents archived or clearly deprecated | Configuration Manager | Phase 1 |
| AUD-13 Feature schema drift | High | Interface | One normative schema and automated validation | AOCS Lead | Phase 1 |
| AUD-14 Risk/approval binding absent | High | Governance | Approval object bound to immutable artifact, scope and expiry | Policy Lead | Phase 1 |
| AUD-15 Service identity absent | High | Service model | Service identity and endpoint contract | DSR Lead | Phase 1 |

## Status
All findings are OPEN at audit creation. This register does not imply implementation work has begun.
