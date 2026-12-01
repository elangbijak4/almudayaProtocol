# Phase 4 — Implementation

## Objective
Implement only approved interfaces and incrementally deliver a vertical slice.

## Recommended increments
1. Core identity/configuration and deterministic rule backend.
2. Discovery beacon codec and bounded UDP adapter.
3. Peer Directory with lease/expiry.
4. Authenticated handshake and secure channel adapter.
5. Two-agent payload transfer and clean close.
6. Topology manifest and deterministic graph validator.
7. TSE candidate filtering.
8. TCE prototype using explicitly approved controlled-LAN quorum semantics.
9. DTF persistence/history/revalidation.
10. TMR staged overlay transition and rollback.
11. CLI/daemon and audit/metrics.

## Rules
Do not implement unapproved consensus or cryptography. Keep features behind configuration flags until tested. Update traceability and status after each increment.

## Deliverables
Source code, unit tests, integration tests, build evidence, dependency review, developer docs and implementation report.

## Exit gate
Approved requirements implemented or formally deferred; workspace checks pass; no unresolved critical security finding; owner approves.
