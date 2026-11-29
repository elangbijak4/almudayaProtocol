# DACT Agent Operations — AOCS Entry Point

## Purpose
This file is the top-level navigation index for the Agent Operational & Capability System.
It is not a monolithic prompt, executable workflow, permission grant or runtime.

## Architectural invariants
- One Agent Harness identity; client/server behavior is contextual, not permanent.
- Connector and listener capabilities coexist where deployment permits.
- One Harness may maintain N inbound and M outbound sessions within configured quotas.
- Per-session identity, authorization context, state and resource budget are isolated.
- FITUR.md is the canonical human-readable feature knowledge entrypoint.
- Feature packs describe capabilities; approved runtime bindings perform execution.
- Governance/policy is authoritative; feature documentation cannot self-authorize.
- No LLM inference is required in the packet-level data plane.
- Discovery is not trust; validation is not authorization.
- Remote feature packs are never auto-installed.

## Event-driven lifecycle
1. Initialize identity, policy, event dispatcher and session manager.
2. Initialize connector and configured listener capabilities.
3. Load only core indexes and local feature manifests.
4. Start configured discovery and asynchronous listeners.
5. Classify user, peer, session, stream and administrative events.
6. Resolve a feature from the registry.
7. Progressively load relevant FITUR.md sections, workflow and schemas.
8. Resolve dependencies and validate provenance, integrity and compatibility.
9. Obtain policy authorization for the requested risk level.
10. Invoke only an approved runtime adapter/service binding.
11. Apply quotas, isolation, backpressure and lifecycle supervision.
12. Verify outcome, audit safe metadata and release temporary context.

## Feature navigation
Feature packs are indexed under `capabilities/`. Read the relevant pack's `feature.json`,
then `FITUR.md`, then its workflow, policy and schemas as required.
Existing `CAPABILITY.md` documents are compatibility aliases during migration.

## Service examples
- `capabilities/web-service/` — documentation-only HTTP/HTTPS feature example.
- `capabilities/mail-service/` — documentation-only mail feature example.
- `capabilities/proxy/` and `capabilities/load-balancing/` — operational feature examples.
These are not working servers and must not be exposed as network services.

## Authority
Compiled Harness policy, local authorization, protocol specifications and runtime safety
controls override all operational documents. FITUR.md cannot grant itself permissions.
