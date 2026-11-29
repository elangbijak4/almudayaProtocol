# Software Architecture Description (SAD) — DACT v0.2.0

## 1. Architectural style

Modular monolith for the PoC. Logical crate boundaries do not imply distributed microservices. Each endpoint runs one Agent Harness with asynchronous subsystems.

## 2. Planes

### Control plane
Discovery, peer directory, authentication orchestration, handshake, intent, topology proposal, consensus, policy, audit, metrics and history.

### Data plane
Authenticated unicast transport, framing, payload transfer, integrity, flow control and optional validated adapters. No LLM in per-packet processing.

## 3. Logical components

- dact-core: identity, shared types, lifecycle and error model.
- dact-harness: orchestration and dependency wiring.
- dact-intelligence: provider abstraction.
- dact-intelligence-rule: deterministic backend.
- dact-discovery: beacon encode/decode and discovery service.
- dact-peer-directory: peer records, lease and status.
- dact-handshake: state machine, transcript binding and negotiation.
- dact-security: identity, trust, policy interfaces and secure transport boundary.
- dact-protocol: wire envelope and versioning.
- dact-network: network observations and adapter interfaces.
- dact-overlay: overlay link/session management.
- dact-topology-model: graph, manifest, constraints and validation.
- dact-topology-consensus: proposal, membership, quorum, epoch and commit abstractions.
- dact-topology-selection: candidate evaluation under hard constraints.
- dact-topology-runtime: staged deployment, health check and rollback.
- dact-topology-fingerprint: DTF manifest/history/reconstruction.
- dact-fingerprint: communication/session fingerprint.
- dact-policy: deterministic policy evaluation.
- dact-mcp: allowlisted tool interface.
- dact-jit and dact-ecr: validated profile composition and ephemeral lifecycle.
- dact-storage: persistence boundary.
- dact-cli / dact-daemon: operator interfaces.

## 4. Dependency direction

Domain model crates must not depend on CLI/daemon. Adapters depend on domain traits; domain crates do not depend on concrete network backends. Avoid circular dependencies. `dact-core` must remain small.

## 5. Discovery model

Preferred LAN experiment: UDP multicast on configured interface/group/port. Optional IPv4 broadcast adapter. mDNS/DNS-SD or registry adapters may be added later. Discovery is not TCP broadcast. Do not inspect unrelated TCP traffic.

## 6. Peer trust model

Beacon => candidate/unverified. Handshake => authenticated identity. Policy validation => authorized peer/session. Verified identity does not automatically authorize every capability.

## 7. Handshake model

DISCOVERED → HELLO → AUTHENTICATING → CAPABILITY_EXCHANGE → POLICY_CHECK → NEGOTIATING → COMMITTING → CHANNEL_SETUP → READY → ESTABLISHED → CLOSING → CLOSED. Any pre-established failure leads to ABORTED with cleanup. Secure channel must use a reviewed TLS 1.3 or QUIC/TLS adapter.

## 8. Topology model

Represent overlay topology as a versioned graph manifest. Nodes are agent/relay identities; edges are authorized logical links. Manifest includes topology ID, schema/version, epoch, membership, node roles, allowed edges, adapters, policy constraints, expiry, provenance and approval evidence.

## 9. Consensus model

Keep consensus algorithm behind an interface. The PoC may begin with a simple authenticated quorum in a controlled LAN, only after threat-model review. Do not label this Byzantine fault tolerant. Define membership changes, epoch, quorum, timeout, partitions and commit semantics before implementation.

## 10. Morphing model

Prepare → Validate → Stage → Activate → Verify → Commit/Retire old links. On failure: Abort/Rollback. Prefer make-before-break where feasible. Physical network mutation is out of initial scope.

## 11. Persistence

Persist non-secret peer/topology history and audit metadata. Secrets belong in an OS secret store or protected ephemeral memory, never in DTF/CF.

## 12. Failure domains

Network partition, peer churn, stale beacons, forged metrics, clock skew, replay, endpoint change, quorum loss, manifest mismatch, relay failure, partial deployment, rollback failure and storage corruption.
