# ADR-030: Deterministic Coordinator Consensus Profile for PoC

**Status:** Proposed

**Context:** A bounded PoC needs deterministic proposal ordering and testable quorum semantics without claiming BFT.

**Decision proposal:** Select a deterministic coordinator as the lexicographically smallest eligible authenticated Harness UUID in the session. The coordinator serializes one active proposal round. Eligible membership is snapshotted at proposal creation. Quorum is `floor(N/2)+1`. Coordinator failure before commit causes timeout/abort and preserves the previous topology; no automatic leader election is included in this PoC.

**Trade-off:** Simple, deterministic, testable crash/omission profile; coordinator availability is a limitation. This is not decentralized BFT consensus.

**Status note:** This ADR remains Proposed until explicitly approved.
