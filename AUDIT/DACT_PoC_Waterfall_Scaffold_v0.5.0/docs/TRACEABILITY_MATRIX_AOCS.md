# AOCS Requirements Traceability (Initial)

| ID | Requirement | Design | Verification |
|---|---|---|---|
| AOCS-001 | Local capability registry | AOCS_SPEC | Registry unit tests |
| AOCS-002 | Progressive instruction loading | AOCS_SPEC | Loader tests |
| AOCS-003 | Dependency/version resolution | CAPABILITY_PACK_SPEC | Resolver tests |
| AOCS-004 | Provenance/integrity validation | AOCS_SECURITY_ADDENDUM | Signature/digest tests |
| AOCS-005 | No auto-trust of peer packs | AOCS_SPEC | Remote discovery security test |
| AOCS-006 | Governance separation | ADR-013 | Permission escalation tests |
| AOCS-007 | Deterministic no-LLM mode | EVENT_DRIVEN_RUNTIME_SPEC | Backend-disabled tests |
| AOCS-008 | Safe lifecycle/rollback | CAPABILITY_PACK_SPEC | Update/rollback tests |
