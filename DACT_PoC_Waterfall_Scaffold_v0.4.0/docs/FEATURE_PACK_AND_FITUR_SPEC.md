# Dynamic Feature Pack and FITUR.md Specification

## Objective
Represent new operational capabilities as discoverable, versioned Feature Packs rather than
adding a hard-coded service-type catalogue to DACT Core.

## FITUR.md role
`FITUR.md` is the human-readable operational knowledge entry point for a feature. It explains
purpose, use cases, operating procedures, configuration concepts, constraints, workflows and
examples. It is declarative knowledge, not executable code, a security boundary, or an
authorization grant.

## Generic Feature Pack contents
- `FITUR.md`: primary feature documentation.
- `feature.json`: machine-readable identity, version, compatibility, contracts and entrypoints.
- `WORKFLOW.md`: lifecycle and operational workflow.
- `POLICY.md`: feature-specific policy requirements; cannot override local policy.
- `schemas/`: input, output, configuration and event contracts.
- `dependencies.json`: feature, adapter and runtime dependencies.
- `runtime/`: references to approved adapters or sandboxed artifacts.
- `tests/`: conformance, validation and compatibility evidence.
- `provenance/`: publisher, digest, signature and source information.

## Core rule
Adding a new feature pack must not require a service-specific enum or branch in DACT Core.
A feature can only execute if it binds to a validated registered adapter, service implementation
or approved sandbox runtime. New execution primitives may still require reviewed runtime work.

## Trust and activation lifecycle
DISCOVERED -> INSPECTED -> STAGED -> DEPENDENCIES_RESOLVED -> VALIDATED
-> AUTHORIZATION_PENDING -> APPROVED -> ACTIVE -> SUSPENDED/REVOKED/REMOVED.

Discovery is not trust. Validation is not authorization. A pack cannot self-authorize.
No remote pack is auto-installed. Updates are immutable versions with pinning, revocation,
staged rollout and rollback.

## Example service feature packs
A web service, mail service, database gateway, proxy or load balancer is a feature category,
not a mandatory DACT Core subsystem. Declare protocol compatibility level and implementation
provenance. Do not claim full HTTP/SMTP compatibility unless conformance/interoperability tests
support that claim.
