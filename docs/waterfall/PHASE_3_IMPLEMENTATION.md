> **Legacy reference:** The canonical Waterfall documents use `PHASE_0X_*.md`. This file is retained for compatibility and must not be treated as a separate phase sequence.

# Phase 3 — Implementation

Implement local-only registry and static pack loading first. Do not implement remote installation,
arbitrary code execution or privileged firewall/routing changes. Add deterministic test fixtures,
schema validation and observability. Implement adapters only after contracts and policy are approved.
