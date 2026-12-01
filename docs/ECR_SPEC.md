# Ephemeral Communication Runtime (ECR) Specification

Version: 0.5.1 — constrained PoC baseline

ECR manages lifecycle of temporary, pre-registered communication profiles and approved runtime
components. Initial PoC does not execute arbitrary generated native code or pack-bundled executable
artifacts. Untrusted dynamic module loading remains disabled.

Lifecycle: `REQUESTED -> RESOLVED -> VALIDATED -> AUTHORIZED -> PREPARED -> LOADED -> READY -> RUNNING
-> TERMINATING -> CLEANED`; failure states include `REJECTED`, `FAILED` and `QUARANTINED`.

Each execution has profile/version, owner session, granted capabilities, CPU/memory/time budget,
file/network access declaration and cleanup policy. Manifest declarations alone are not enforcement.
Execution is disabled unless the chosen OS/runtime boundary can enforce declared limits. The first
implementation may use only reviewed deployment-registered components with documented privilege and
process boundaries.

Acceptance: unknown profiles fail closed; lifecycle transitions are tested; resource-exhaustion tests
prove limits before enabling execution; cleanup is idempotent and secret-safe.
