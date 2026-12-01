# JIT Composition Specification

Version: 0.5.1 — constrained PoC

JIT means selecting and composing validated, pre-registered profiles, codecs and adapters according to
a negotiated capability contract. It does not mean generating novel cryptography or executing arbitrary
code. Composition output is a versioned recipe referencing immutable components and constraints.

The JIT pipeline performs resolve, schema validation, dependency validation, compatibility checks,
resource calculation, policy authorization and deterministic composition. Unknown or mutable dependencies
fail closed. Runtime loading is delegated to the separately governed ECR/DSR boundary.

Acceptance: same inputs and pinned dependencies yield the same recipe; unknown profile, dependency
mismatch, policy denial and resource overrun are rejected.
