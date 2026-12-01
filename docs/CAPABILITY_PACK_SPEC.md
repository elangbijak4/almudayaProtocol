# Capability Pack Specification

A pack contains a manifest, instruction entrypoints, workflows, policy requirements, schemas,
validation evidence, provenance and optional adapter/module references.

Required metadata: capability_id, semantic version, publisher, digest/signature reference,
dependencies, compatibility range, permission declarations, risk class and validation status.

Pack updates are immutable version changes. Support version pinning, revocation, staged rollout,
rollback and dependency lock records. The pack cannot self-authorize its requested permissions.
