# ADR-025 — Configuration and Fail-Closed Defaults

- Status: **APPROVED BY PROJECT OWNER — 2026-11-30**
- Date: 2026-11-29

## Decision
Use a versioned local configuration schema with strict validation. Discovery and listening are opt-in; TLS is mandatory; policy defaults to deny; remote Feature Pack installation and untrusted adapter execution remain disabled. Secrets are external references, never ordinary config literals.

## Consequences
Safer deployment defaults and predictable operator control, with additional configuration steps. Unknown keys fail in strict mode to prevent silent misconfiguration. Environment overrides are documented and non-secret by default.


## Approval record
Approved by the project owner on 2026-11-30. This decision is binding for the DACT v0.5.1 baseline. Any incompatible change requires a superseding ADR.
