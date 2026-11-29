# DACT Service Runtime (DSR) Specification

## Objective
Provide generic facilities for activating feature-bound service instances without embedding
a fixed catalogue of traditional server types into DACT Core.

## Responsibilities
- Service registration and endpoint metadata.
- Request dispatch against declared service contracts.
- Binding to approved native service implementations or protocol adapters.
- Service lifecycle: start, readiness, drain, stop, update and rollback.
- Health checks, observability, resource quotas and isolation.
- Per-service authorization and secret references.

## Implementation modes
1. Native DACT service implementation.
2. Protocol adapter translating an established protocol to a DACT service contract.
3. External service binding/delegation.

## Compatibility declaration
Every feature must declare whether it offers functional emulation, partial protocol compatibility,
or tested protocol conformance. A listening port alone is not proof of protocol compatibility.

## Security boundaries
Feature documentation cannot execute itself or grant privileges. External packs are untrusted
until provenance, integrity, compatibility and validation checks pass. High-risk network services
require explicit policy and authorization. Arbitrary native code execution is not part of this
scaffold baseline.
