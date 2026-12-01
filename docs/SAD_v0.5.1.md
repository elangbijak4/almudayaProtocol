# Software Architecture Description — DACT v0.5.1

- Status: **Phase 2 architecture baseline — submitted for owner approval**
- Architecture source: DACT White Paper English Publication Edition v0.5
- Requirements source: SRS v0.5.1
- Traceability source: TRACEABILITY_MATRIX_v0.5.1
- Scope: controlled-LAN Proof of Concept
- Date: 2026-11-29

## 1. Architecture summary

DACT is a model-agnostic, role-symmetric Agent Harness architecture layered over established
network transports. The initial implementation is a Rust modular monolith with asynchronous
subsystems and explicit crate boundaries. It is not a distributed microservice system.

The Harness is the runtime endpoint; an LLM is an optional intelligence backend. Deterministic
components own identity, parsing, protocol state, authorization, resource limits, session lifecycle,
topology validation and execution supervision.

### Architecture invariants
1. Agent identity belongs to the Harness and is independent of the model.
2. Control plane and data plane have separate interfaces and resource budgets.
3. No LLM inference is required for handshake, parsing, policy enforcement or payload transfer.
4. Discovery creates an unverified candidate only.
5. Authentication, authorization and readiness are independent gates.
6. Each session has isolated identity context, authorization scope, buffers and quotas.
7. Feature Pack knowledge cannot execute code or grant privileges.
8. DSR supervises common service lifecycle; adapter implementation is separately registered.
9. Initial topology changes affect only DACT's logical overlay.
10. Security-critical uncertainty fails closed.

## 2. Architectural style and deployment shape

**Selected style:** modular monolith, asynchronous event-driven runtime.

One process hosts a Harness and its subsystems. The CLI and daemon are deployment entrypoints.
Crates are compile-time modularity and ownership boundaries, not independent network services.
The architecture allows later extraction of subsystems only when justified by operational evidence.

**Initial deployment:** one Harness process per participating host, operator-provisioned identity,
configured discovery interface/group, authenticated unicast transport, local Feature Pack directory,
and local audit/state storage. A deterministic topology coordinator role is assigned to one authorized
Harness for the PoC.

## 3. Logical planes

### 3.1 Control plane
Discovery, Peer Directory, identity/trust, handshake, capability negotiation, policy, session admission,
topology proposal/selection/coordination, AOCS, DSR registry/lifecycle, audit and operator control.

### 3.2 Data plane
Authenticated transport, envelope parsing, stream/session routing, bounded serialization, payload
transfer, flow control and adapter dispatch. The data plane does not call an LLM for each packet,
frame or request.

### 3.3 Intelligence boundary
Optional backend receives a minimal task context and returns an advisory proposal. The proposal is
schema-validated and evaluated by deterministic policy and runtime logic. Backend failure must not
disable core communication.

## 4. Component responsibilities

| Component / crate | Primary responsibility | Must not own |
|---|---|---|
| dact-core | Stable domain types, IDs, errors, version primitives | I/O, policy decisions, model calls |
| dact-harness | Composition root and lifecycle orchestration | Wire parsing or custom crypto |
| dact-security | Identity references, trust validation interfaces, secure-channel policy | Custom cryptographic primitives |
| dact-discovery | Scoped UDP multicast beacon transport and parser | Peer authorization |
| dact-peer-directory | Candidate/peer records, lease and reachability state | Credential authority |
| dact-handshake | Deterministic handshake state machine and transcript context | Transport cryptography implementation |
| dact-negotiation | Capability/profile intersection and version rules | Privilege grants |
| dact-protocol | Versioned envelope, codecs and parser limits | Socket ownership or policy |
| dact-network | Transport interfaces and network observations | Topology authorization |
| dact-overlay | Logical overlay links and route selection bindings | OS route/firewall mutation |
| dact-session-manager | Inbound/outbound session contexts, admission, quotas and lifecycle | Global identity provisioning |
| dact-policy | Deterministic authorization decisions and policy references | Inference/model authority |
| dact-topology-model | Graph, manifest, constraints and validation | Commit authority |
| dact-topology-consensus | Single authenticated coordinator workflow | BFT/quorum claim |
| dact-topology-selection | Hard-constraint filtering and candidate scoring | Policy override |
| dact-topology-runtime | Staged overlay activation, verify and rollback | Physical network mutation |
| dact-topology-fingerprint | Non-secret DTF recipes and provenance | Secrets or authorization |
| dact-fingerprint | Non-secret communication metadata | Private payload or keys |
| dact-aocs | Feature knowledge, manifest validation, dependency resolution | Privilege grants or executable loading |
| dact-service-runtime | Service registry, adapter binding supervision and dispatch | Trust-root administration |
| dact-jit | Deterministic composition of pre-registered profiles | Arbitrary code generation |
| dact-ecr | Approved ephemeral lifecycle and resource boundary | Untrusted pack code execution |
| dact-mcp | Allowlisted tool boundary and input/output validation | Direct policy bypass |
| dact-intelligence | Backend abstraction and advisory request contract | Identity or authorization |
| dact-intelligence-rule | Deterministic fallback/advisory backend | Network access by default |
| dact-storage | Persistence interfaces and safe metadata storage | Secret policy decisions |
| dact-cli | Operator commands and configuration UX | Domain implementation |
| dact-daemon | Process startup, signal handling and dependency wiring | Business logic |

## 5. Component interaction

### 5.1 Discovery and authenticated session
1. Discovery adapter emits/receives a bounded beacon on configured LAN scope.
2. Peer Directory records a time-limited `UNVERIFIED_CANDIDATE`.
3. Operator policy and endpoint selection determine whether a connection attempt may proceed.
4. Connector opens a unicast transport to the candidate endpoint.
5. Secure transport authenticates peer credentials against operator-managed trust anchors.
6. Handshake binds peer identities, nonces, protocol versions and selected parameters.
7. Negotiation computes the safe compatible capability/profile intersection.
8. Policy evaluates peer, requested service, scope and resource budget.
9. Session Manager creates the isolated session only after all gates pass.
10. Session enters `ESTABLISHED`; only then may protected payload flow.

### 5.2 Incoming session
Listener runtime accepts only on configured endpoints. It applies connection admission limits before
expensive work, performs secure transport authentication, then runs the same handshake and policy gates.
Initiator/responder roles are session-local and do not alter requester/provider authorization.

### 5.3 Service invocation
A request is authorized against session and service scopes. AOCS resolves the Feature Pack metadata
and registered adapter reference. Harness policy authorizes the exact operation. DSR stages/dispatches
only the approved adapter binding. In the initial PoC, inert/mock adapters may exercise lifecycle;
untrusted adapter execution remains disabled.

### 5.4 Topology update
Network observations are normalized with provenance and staleness. TSE filters hard constraints before
scoring. TCE's single authorized coordinator issues a proposal/commit sequence. TMR validates and stages
overlay changes, activates candidate links, verifies control/data reachability, then commits or rolls back.
No operating-system route, firewall or physical network configuration is changed.

## 6. Transport architecture decision

### 6.1 Initial profile
- Discovery: scoped UDP multicast on operator-configured interface, group and port.
- Session transport: TCP unicast protected by TLS 1.3 using a reviewed implementation.
- Baseline session mapping: one DACT session per authenticated TCP/TLS connection.
- Application framing: DACT versioned envelope with strict maximum lengths.
- Stream multiplexing: not assumed in baseline; additional logical streams require an explicit profile
  and transport-specific flow-control contract.
- ALPN/application protocol identifier: `dact/0.5` for the initial protocol family, subject to final
  wire-profile registration in Phase 3.
- QUIC: deferred as a later transport adapter; not required to establish the first PoC.

Rationale: TCP/TLS 1.3 offers a comparatively simple, widely supported baseline for authenticated
unicast communication. Keeping discovery on UDP avoids confusing LAN discovery with session transport.
A single session per connection avoids inventing multiplexing semantics prematurely.

### 6.2 Cryptographic boundary
DACT does not implement TLS, certificate validation algorithms or cryptographic primitives itself.
The secure transport adapter delegates cryptographic operations and certificate verification to a
selected maintained implementation. The exact crate/version, trust-store integration, certificate
identity mapping and platform support must be pinned in Phase 3 dependency selection and verified
before network execution is enabled.

## 7. Trust boundaries

| Boundary | Untrusted input | Enforcement point |
|---|---|---|
| LAN discovery → Peer Directory | Beacon fields, endpoint claims, capabilities | Bounded parser, rate limit, lease, unverified state |
| Peer → secure channel | Certificate/identity and handshake transcript | TLS library, trust anchors, handshake validation |
| Authenticated peer → session | Capability request, service request, payload metadata | Negotiation, schema validation, policy, quotas |
| Intelligence backend → Harness | Model response, tool proposal | Typed response schema, deterministic policy |
| MCP server/tool → Harness | Tool result and resource content | Allowlist, validation, output sanitization, policy re-check |
| Feature Pack → AOCS | Markdown, manifest, dependencies, provenance claims | Schema, local install allowlist, digest, dependency validation |
| Feature Pack → DSR | Adapter binding and requested capabilities | Deployment registry, explicit approval, runtime boundary |
| Topology metrics → TSE | Peer-advertised and measured observations | Provenance, staleness and plausibility filters |
| Topology proposal → TMR | Graph, edges, activation plan | Graph validator, policy approval, staged deployment |
| Runtime → storage/audit | Event fields and metadata | Secret redaction, schema, access and retention policy |

## 8. Dependency direction

Dependency rules:
- `dact-core` is the lowest-level domain crate and must not depend on other DACT crates.
- Domain crates depend on `dact-core`, not on CLI, daemon or concrete platform adapters.
- Protocol types do not depend on socket implementations.
- Handshake depends on identity/transport abstractions and negotiation contracts, not concrete TLS internals.
- Session Manager coordinates session abstractions and does not own a concrete transport.
- Policy is called by orchestrators and enforcement points; policy must not call models.
- AOCS validates and resolves metadata; DSR owns adapter lifecycle; neither may self-authorize.
- DSR depends on adapter interface contracts and policy decision interfaces, not pack-bundled code.
- CLI/daemon depend inward on Harness composition and configuration contracts.
- No cyclic crate dependencies. Shared types belong in `dact-core` or narrowly scoped contract crates.

## 9. Session isolation and concurrency model

Each session has independent:
- session ID and authenticated peer identity reference;
- initiator/responder context and transaction role context;
- negotiated profile and protocol version;
- authorization decision/reference and service scope;
- bounded control/data queues and resource budget;
- cancellation token, timers, lifecycle and observability context.

Admission control applies before allocating session-heavy state. Inbound and outbound limits are independent.
A session close, timeout, revocation or peer failure must not mutate another session's private state.
Connection pooling is not enabled in the first implementation unless session isolation and transport
semantics are proven. Backpressure is mandatory; no unbounded peer-controlled queues.

## 10. Feature Pack and adapter architecture

`FITUR.md` is human-readable operational knowledge. `feature.json` is the machine-readable manifest.
The manifest references adapter IDs and interface versions; it does not carry execution authority.

Initial lifecycle:
`LOCAL_DISCOVERY -> SCHEMA_VALIDATION -> DIGEST_CHECK -> DEPENDENCY_RESOLUTION
-> COMPATIBILITY_CHECK -> POLICY_APPROVAL -> STAGING -> READY`

Remote discovery is not installation. Only operator-installed local packs are eligible. Adapter references
must resolve to deployment-registered implementations. The initial PoC may use inert mock adapters to
test lifecycle and authorization. Actual adapter execution is disabled until a verified isolation boundary
is selected and tested.

## 11. Topology architecture

The topology is a logical overlay graph `G=(V,E,A)`. Graph validation checks authenticated membership,
allowed edges, constraints, monotonic epoch, provenance and expiry. TSE removes candidates that violate
hard constraints before preference scoring. The single coordinator is an authorized decision-maker for
the PoC, not a BFT consensus network.

Morphing lifecycle:
`PREPARE -> VALIDATE -> STAGE -> ACTIVATE -> VERIFY -> COMMIT`
Failure:
`ABORT -> ROLLBACK -> VERIFY_ROLLBACK`.
The old path remains available until candidate path verification succeeds where make-before-break is
possible. Uncertain rollback blocks further morphing and raises an operator-visible fault.

## 12. Persistence and secret handling

Persist non-secret peer references, configuration, topology manifests, event metadata and versioned
artifact digests. Private keys and credentials remain in OS-protected storage or approved secret store.
Session keys and sensitive transient material remain in the secure transport/runtime boundary.
No secrets or sensitive payloads in CF, DTF, logs, metrics, Feature Pack manifests or model context.

## 13. Failure domains and behavior

| Failure | Required behavior |
|---|---|
| Discovery flood / malformed beacon | Rate-limit, reject, retain bounded memory |
| Unknown or revoked identity | Fail closed; no protected session |
| Handshake timeout / invalid transition | Abort and cleanup |
| Negotiation incompatibility | Reject session before payload |
| Session quota exhaustion | Reject/defer with bounded overload signal |
| Peer loss | Mark session failed, cancel work, preserve other sessions |
| Intelligence backend outage | Deterministic communication continues |
| Policy service unavailable | Deny security-sensitive action |
| Coordinator unavailable/ambiguous | Stop new topology commits |
| Topology stage/verify failure | Roll back; retain old path if safe |
| Feature Pack invalid or remote | Keep inactive; record reason |
| Adapter not registered/approved | Reject; do not load |
| Adapter execution boundary unverified | Execution disabled |
| Audit/storage failure | Fail closed for security-critical actions; preserve bounded local diagnostics |
| Process shutdown | Stop admissions, drain/cancel sessions, close transport, flush safe audit metadata |

## 14. Quality attributes and architecture tactics

- Security: least privilege, fail-closed validation, no custom crypto, explicit trust boundaries.
- Reliability: bounded retries/timeouts, idempotent cleanup, staged activation and rollback.
- Performance: no model in data path, bounded queues, asynchronous I/O, measured profiles.
- Scalability: independent N/M session limits; no unbounded connection fan-out.
- Modifiability: modular crate ownership and versioned contracts.
- Portability: explicit target matrix; no platform-neutral isolation claim without evidence.
- Observability: correlated lifecycle events with secret-safe metadata.
- Interoperability: explicit protocol/transport profile and version negotiation.

## 15. Architecture decisions and implementation gates

| Decision | Phase 2 disposition | Implementation gate |
|---|---|---|
| Modular monolith | Selected | Keep dependency graph acyclic |
| Rust async runtime | Selected | Pin toolchain and validate build |
| UDP multicast discovery | Selected for controlled LAN | Interface/group/port config and rate limits |
| TCP + TLS 1.3 unicast | Selected baseline | Pin reviewed TLS implementation and test cert validation |
| One session per TLS connection | Selected baseline | Session isolation and lifecycle tests |
| QUIC | Deferred | Separate adapter/profile ADR |
| Single deterministic topology coordinator | Selected | Fail closed on coordinator uncertainty |
| Overlay-only topology mutation | Selected | No privileged OS route/firewall mutation |
| Local Feature Packs only | Selected | Manifest/digest/dependency validation |
| Registered adapters, inert mock execution | Selected | Actual execution blocked pending isolation proof |
| MCP read/propose only | Selected | Mutation handlers disabled |
| No LLM in data path | Mandatory invariant | Instrumented test evidence |

## 16. Phase 2 completion criteria

Phase 2 is complete when:
1. This SAD and its diagrams are accepted.
2. Component ownership and dependency direction are approved.
3. Transport profile and deferred transport decisions are explicit.
4. Trust boundaries and failure behavior are accepted.
5. Architecture decisions are recorded as ADRs.
6. The dependency graph is acyclic by design.
7. Phase 3 has a finite implementation baseline and explicit non-goals.

No code compilation, runtime, security, load or interoperability result is implied by this architecture document.
