# Dynamic Feature Pack and FITUR.md Specification

Version: 0.5.0  
Status: Architecture specification; implementation pending.

## Objective
Represent operational capabilities as discoverable, versioned Feature Packs rather than adding
a hard-coded service-type catalogue to DACT Core. A pack may declare a runtime adapter binding,
but cannot grant itself permission to execute that adapter.

## FITUR.md role
`FITUR.md` is the human-readable operational knowledge entry point. It explains purpose, use cases,
procedures, configuration, constraints, workflows and examples. Markdown is declarative knowledge:
it is not executable code, a security boundary or an authorization grant.

## Generic Feature Pack contents
- `FITUR.md`: primary human-readable feature entry point.
- `feature.json`: machine-readable identity, version, contracts and entrypoints.
- `WORKFLOW.md`: operational lifecycle and workflows.
- `POLICY.md`: requested policy constraints; cannot override local policy.
- `schemas/`: input, output, configuration, event and adapter-interface schemas.
- `dependencies.json`: feature, adapter and runtime dependencies.
- `runtime/`: adapter references/bindings and supported artifact metadata.
- `tests/`: conformance, validation and compatibility evidence.
- `provenance/`: publisher, digest, signature and source information.

## Adapter declaration
A feature manifest should declare, where applicable:
- adapter ID and version/range;
- interface contract and contract version;
- adapter source/distribution reference;
- requested capabilities/permissions (not granted permissions);
- dependency constraints;
- resource profile and concurrency expectations;
- supported runtime/sandbox profile;
- compatibility level and evidence references;
- provenance and integrity metadata.

A pack may reference a deployment-registered adapter, a separately approved adapter artifact,
a constrained sandbox artifact where supported, or an external service binding. The pack cannot
silently bundle and execute arbitrary native code.

## Trust and activation lifecycle
`DISCOVERED -> INSPECTED -> STAGED -> DEPENDENCIES_RESOLVED -> VALIDATED
-> AUTHORIZATION_PENDING -> APPROVED -> ACTIVE -> SUSPENDED/REVOKED/REMOVED`.

Adapter lifecycle is separately governed by the DSR contract:
`DECLARED -> RESOLVED -> VALIDATED -> AUTHORIZATION_PENDING -> APPROVED
-> STAGED -> LOADED -> READY -> ACTIVE`.

Discovery is not trust. Validation is not authorization. A pack cannot self-authorize. No remote
pack is auto-installed. Updates are immutable versions with pinning, revocation, staged rollout
and rollback.

## Responsibilities and authority
AOCS manages knowledge, discovery, dependency resolution, validation workflow and lifecycle
records. DSR manages adapter binding and runtime lifecycle. Harness policy remains authoritative
for authorization. No one component may infer permission from another component's successful
validation result.

## Example service feature packs
Web service, mail service, database gateway, proxy and load balancer are feature categories, not
mandatory DACT Core subsystems. Declare protocol compatibility level and implementation
provenance. Do not claim full HTTP/SMTP compatibility without conformance/interoperability tests.

## Scaffold limitations
Example packs are illustrative and unsigned/non-executable. The scaffold does not install remote
packs, verify production signatures, execute adapters or provide a production sandbox.


## v0.5.1 normative schema
The machine-readable manifest contract is `schemas/feature-pack.schema.v0.5.1.json`. Bundled illustrative packs have been migrated to schema_version `0.5.1` and are subject to static validation. Their integrity state is `local_static_validation_only`; this is not a publisher signature or security certification.
