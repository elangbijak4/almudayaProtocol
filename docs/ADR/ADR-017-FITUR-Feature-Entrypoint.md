# ADR-017: FITUR.md as Feature Knowledge Entrypoint

- Status: Proposed
- Context: The v0.5 white paper standardizes a human-readable feature entrypoint.
- Decision: FITUR.md is the canonical feature knowledge document. CAPABILITY.md is retained as
  a temporary compatibility alias where present.
- Consequences: Markdown remains non-executable and cannot grant permission. AOCS loads relevant
  sections progressively; manifest and runtime binding remain separate.
