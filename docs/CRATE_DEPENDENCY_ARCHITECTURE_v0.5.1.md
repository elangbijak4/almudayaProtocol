# Crate Dependency Architecture — v0.5.1

## Dependency rules
The graph below is an architectural dependency policy, not a claim that current Cargo manifests
already implement every edge. All dependencies point from outer orchestration/adapters toward
inner contracts. No cycle is permitted.

## Layer ownership
- L0 contracts: `dact-core`.
- L1 domain engines: protocol, policy, negotiation, topology model, fingerprint.
- L2 lifecycle coordinators: discovery, peer directory, handshake, session manager, AOCS, DSR,
  topology engines, JIT/ECR, MCP and intelligence.
- L3 platform adapters: network/transport and storage implementations.
- L4 composition: Harness, CLI and daemon.

## Intended dependency graph

```mermaid
flowchart TB
  Entrypoints["dact-cli / dact-daemon"]
  Composition["dact-harness"]
  Runtime["Subsystem coordinators and engines"]
  Adapters["Network / overlay / storage adapters"]
  Domain["Protocol / policy / negotiation / topology contracts"]
  Core["dact-core"]
  Entrypoints --> Composition
  Composition --> Runtime
  Composition --> Adapters
  Runtime --> Domain
  Adapters --> Domain
  Domain --> Core
```

## Explicit edges and restrictions
- Every DACT crate may depend on `dact-core`.
- `dact-handshake` may depend on protocol, negotiation and security contracts.
- `dact-session-manager` may depend on core, protocol contracts and policy interfaces; it must not depend
  on CLI/daemon or a concrete TLS socket implementation.
- `dact-discovery` may depend on core and network adapter interfaces; it must not depend on policy internals.
- `dact-peer-directory` may depend on core and storage interfaces.
- `dact-topology-consensus` depends on topology model and policy interfaces; it does not implement BFT.
- `dact-topology-selection` depends on topology model and network observation contracts.
- `dact-topology-runtime` depends on topology model, overlay interfaces and policy.
- `dact-aocs` depends on feature schema, core and storage contracts; no executable loading.
- `dact-service-runtime` depends on adapter contracts, policy interfaces and resource/lifecycle abstractions.
- `dact-jit` composes registered profile references; `dact-ecr` owns lifecycle but cannot enable untrusted code.
- `dact-intelligence` exposes an advisory interface; policy and data-plane crates must not depend on it.
- `dact-harness` is the composition root and may depend on subsystem crates.
- `dact-cli` and `dact-daemon` depend on `dact-harness`; no domain crate depends on either.
- Platform-specific concrete adapters are injected into the composition root, never imported by domain models.

## Phase 3 enforcement
The Phase 3 crate manifest review must generate a machine-readable dependency graph from Cargo metadata,
detect cycles, and compare actual edges with this policy. This markdown graph is not build evidence.
