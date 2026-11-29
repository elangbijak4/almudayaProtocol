# Dynamic Topology Fingerprint (DTF) Specification

## Purpose

Versioned reference to a previously committed overlay topology, for audit, comparison and guarded reconstruction.

## Fields

dtf_id, schema_version, topology_id, topology_version, epoch, manifest_hash, membership snapshot/reference, node roles, allowed edges, adapter identifiers/versions, policy reference, intent class, validation results, approval evidence, performance summary, provenance, timestamps, expiry and artifact references.

## Never store

Credentials, API keys, private keys, session keys, raw secrets, sensitive payloads or unnecessary personal data.

## Reconstruction

1. Load and validate schema/provenance.
2. Verify manifest integrity and revocation state.
3. Re-authenticate current peers.
4. Compare current membership, endpoints, capabilities and policy.
5. Re-evaluate current network conditions.
6. Require new consensus/authorization for material changes.
7. Commit a new version/epoch if successful.
8. Record reconstruction result and lineage.

A hash alone is not enough to reconstruct. Store or reference a versioned manifest and validated artifacts in controlled storage.
