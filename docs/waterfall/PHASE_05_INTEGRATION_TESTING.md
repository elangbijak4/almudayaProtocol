# Phase 5 — Integration Testing

## Objective
Verify that modules interact correctly in controlled multi-agent environments.

## Scenarios
- Two-agent LAN discovery and authenticated session.
- Three-agent discovery, directory convergence and topology proposal.
- Quorum commit and epoch progression.
- DTF archive/reload/reconstruction after fresh validation.
- Morphing between approved overlay templates.
- Peer loss, relay loss, timeout, partition and rollback.
- Model backend unavailable while deterministic communication remains operational.

## Deliverables
Integration test reports, reproducible fixtures/configs, logs/metrics, defect register and updated traceability.

## Exit gate
All critical integration scenarios pass; failures have severity and owner; no critical unresolved defect.
