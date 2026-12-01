# ADR-005: Ephemeral Runtime Strategy

- Status: **Accepted for constrained initial PoC scope**
- Decision date: 2026-11-29

The initial PoC composes only validated, pre-registered profiles and deployment-registered reviewed
components. Arbitrary native code generation, pack-bundled executable loading and untrusted dynamic
module execution are disabled.

ECR lifecycle and resource requirements are specified, but actual execution remains disabled unless
the selected OS/runtime boundary can enforce the declared limits and passes security tests. Sandboxed
WASM or isolated process execution is a future decision requiring a separate threat model and ADR.

Acceptance: unknown profiles fail closed; lifecycle and cleanup tests pass; resource enforcement is
demonstrated before enabling execution.
