# Security Architecture Index

Canonical security requirements and contracts:
- `SECURITY_MODEL.md` — assets, threats, trust boundaries and baseline assumptions.
- `IDENTITY_AND_TRUST_SPEC.md` — operator enrollment, trust anchors, rotation and revocation.
- `MCP_SPEC.md` — tool trust and read/propose/mutate separation.
- `ADAPTER_BINDING_SPEC.md` — adapter trust, authorization binding and deferred execution.
- `ECR_SPEC.md` — ephemeral runtime boundary and execution disablement conditions.
- `AUDIT_EVENT_SPEC.md` — secret-safe event model and audit access.
- `FEATURE_PACK_SCHEMA_v0.5.1.md` — pack schema and local-only trust baseline.

Core invariants: discovery != trust; validation != authorization; policy is authoritative; no auto-install;
no arbitrary native code in baseline; fail closed; least privilege; bounded resources; secret-safe logs.
