# Adapter Lifecycle Contract

Version: 0.5.0  
Normative status: acceptance requirements for future implementation.

## Contract objectives
Provide one stable lifecycle interface for heterogeneous Feature Pack adapters while allowing
their internal implementations to differ.

## Required phases
| Phase | Required behavior |
|---|---|
| DECLARED | Pack declares adapter identity, contract, version, dependencies and requested capabilities. |
| DISCOVERED | Candidate is found; it remains untrusted. |
| RESOLVED | Exact adapter and dependency versions are resolved. |
| INSPECTED | Manifest, provenance, integrity metadata and compatibility claims are inspected. |
| VALIDATED | Schema, contract, dependency and policy preconditions are checked. |
| AUTHORIZATION_PENDING | Authoritative policy decision is requested. |
| APPROVED | Explicit authorization decision and scope are recorded. |
| STAGED | Adapter is prepared without serving requests. |
| LOADED | Approved runtime loads/binds the adapter through an approved boundary. |
| READY | Readiness and health checks pass. |
| ACTIVE | Admission is enabled within granted scope and resource budget. |
| DRAINING | New work is rejected; in-flight work follows explicit drain/cancel policy. |
| STOPPING | Adapter shutdown is requested with bounded timeout. |
| UNLOADED | Runtime binding is removed. |
| CLEANED | Resources and ephemeral state are released; audit record is retained. |

## Failure and revocation
Failure may transition to REJECTED, QUARANTINED or FAILED. Revocation must block new admissions
immediately after policy application, then drain/cancel in-flight work according to policy.
Cleanup must be idempotent. Recovery/retry must not bypass approval or revocation.

## Required interface operations
Future implementation must expose equivalent operations for:
- inspect/validate;
- request authorization;
- stage/load;
- readiness;
- activate/deactivate;
- drain/cancel;
- unload/cleanup;
- health/status;
- lifecycle event reporting.

The interface shape and error taxonomy are detailed-design deliverables, not fixed Rust APIs yet.

## Isolation and resource controls
Every adapter instance must have an explicit identity, owner, session/service scope, resource budget,
concurrency limit and granted capability set. Enforcement must be implemented at a verified
runtime boundary; manifest declarations alone are insufficient.

## Observability
Emit structured events for transitions, decision references, adapter/version identifiers,
correlation IDs, resource-limit events and failure reasons. Do not log secrets or sensitive payloads.
