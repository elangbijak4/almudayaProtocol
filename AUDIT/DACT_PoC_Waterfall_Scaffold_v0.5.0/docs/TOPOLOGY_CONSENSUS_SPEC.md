# Topology Consensus Engine (TCE) Specification

## Responsibilities

Collect proposals, validate membership, coordinate agreement/quorum, bind decisions to topology manifest and epoch, commit or abort, and publish auditable outcome.

## Inputs

Authenticated agent membership, observations with provenance, candidate manifest, policy constraints, current epoch, quorum policy and deadlines.

## Output

Committed topology decision with topology_id, version, epoch, manifest_hash, membership snapshot, approval evidence, validity interval and decision reason.

## Required semantics

- Membership is authenticated and authorized.
- Quorum definition is explicit.
- Epoch/term is monotonic.
- Duplicate/replayed votes are rejected.
- Commit is idempotent.
- Partition behavior is defined.
- Loss of quorum prevents new commit.
- A consensus result does not authorize privileged network mutation.
- Do not claim BFT unless algorithm and assumptions are formally reviewed.

## PoC progression

Stage 1: deterministic single-coordinator proposal in local test harness (simulation only).  
Stage 2: authenticated quorum among controlled LAN agents after threat model approval.  
Stage 3: compare appropriate established consensus protocols if scale/fault model requires it.
