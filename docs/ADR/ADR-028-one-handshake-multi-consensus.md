# ADR-028: One Handshake, Multi-Consensus

**Status:** Proposed  
**Context:** DACT must establish peer identity and a baseline session contract once, then permit repeated shared-topology decisions during the active session without repeating transport authentication for each topology update.

**Decision proposal:** Keep the initial authenticated handshake distinct from subsequent topology consensus. Consensus rounds bind to the active session, membership snapshot, proposal ID, base epoch, and manifest hash. A topology commit does not create a new TLS session or redo the initial handshake.

**Consequences:** Reduces repeated setup overhead and makes topology evolution a session-level operation. Certificate expiry, revocation, key update, authorization change, and session termination remain independently enforced. Authentication is not treated as perpetual authorization.

**Status note:** This ADR remains Proposed until explicitly approved.
