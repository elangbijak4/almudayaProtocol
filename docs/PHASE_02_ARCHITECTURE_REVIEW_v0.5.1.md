# Phase 2 — System Architecture Review

- Status: **APPROVED BY PROJECT OWNER — 2026-11-29**
- Baseline: SRS v0.5.1; White Paper v0.5
- Approved decisions: ADR-021, ADR-022, ADR-023

## Owner approval record
On 2026-11-29, the project owner explicitly approved all three Phase 2 architecture decisions:
- ADR-021: UDP multicast discovery (configured LAN only) and TCP/TLS 1.3 sessions.
- ADR-022: Rust modular monolith, one process per Harness.
- ADR-023: one DACT session per authenticated TCP/TLS connection.

These decisions are binding for the v0.5.1 PoC baseline. Changes require a new superseding ADR and impact review.

## Accepted architecture baseline
- One Rust modular-monolith process per Harness.
- UDP multicast discovery on configured LAN scope only.
- TCP unicast + TLS 1.3 for initial authenticated sessions.
- One DACT session per secure transport connection.
- Optional intelligence backend; deterministic core.
- Single authorized topology coordinator; overlay-only changes.
- Local operator-installed Feature Packs.
- Deployment-registered adapters; inert/mock adapter lifecycle only until isolation is verified.
- MCP read/propose only; no privileged mutation.

## Limitations
Approval is architectural acceptance, not implementation, compilation, integration testing, security certification or interoperability validation. Exact TLS dependency and wire details were delegated to Phase 3.
