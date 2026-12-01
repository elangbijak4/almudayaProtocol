# DACT AOCS Specification (Architecture baseline v0.5.1)

## Objective
Provide dynamic operational knowledge and capability management without making the Harness
depend on a monolithic prompt or hard-coded knowledge of every feature.

## Architectural contract
- AOCS indexes, discovers, loads and orchestrates capability packs.
- Markdown documents explain capabilities and workflows; they are not executable.
- JSON/YAML manifests declare metadata, dependencies, permissions and runtime bindings.
- Runtime adapters perform technical execution.
- Governance independently controls trust, authorization, validation and audit.
- The system must support deterministic operation without an LLM.

## Required components
OKE, Capability Registry, Capability Discovery Engine, Instruction Loading Engine,
Capability Dependency Resolver, Workflow Orchestration Engine, Capability Validation Engine,
and Capability Lifecycle Manager.

## Lifecycle
DISCOVERED -> STAGED -> VALIDATING -> VALIDATED -> AUTHORIZATION_PENDING
-> APPROVED -> ACTIVE -> SUSPENDED/REVOKED.

A peer advertisement creates only DISCOVERED state. No remote pack is auto-installed.
Activation requires provenance and integrity checks, dependency resolution, compatibility
checks, security validation and policy authorization.

## Non-goals for this scaffold
No arbitrary code execution, no automatic privileged network changes, no cryptographic primitive
generation, no unreviewed remote pack installation, and no claim of production readiness.


## v0.5 white-paper alignment
- `FITUR.md` is the canonical human-readable feature entrypoint.
- `CAPABILITY.md` may remain as a temporary compatibility alias.
- Generic Feature Pack manifests describe runtime binding and compatibility.
- Service categories are feature packs, not hard-coded DACT Core types.
- AOCS coordinates knowledge and lifecycle; DSR executes approved service bindings.
