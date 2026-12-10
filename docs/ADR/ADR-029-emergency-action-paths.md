# ADR-029: Emergency Local and Shared Action Paths

**Status:** Approved (Project Owner — 2026-12-10)

**Decision proposal:**
1. Emergency Local Action may execute without global consensus only when pre-authorized, local in effect, and proven not to change shared session contract or topology.
2. Emergency Shared Topology Change remains subject to strict-majority quorum and all security/validation gates, but may use expedited deadlines and priority scheduling.

Urgency never bypasses authentication, authorization, trust boundaries, or runtime validation.

**Status note:** Formally approved by the Project Owner on 2026-12-10. Pass 2 remediation enforced fail-closed policy checks on `EmergencySharedPropose` both locally (`plan_and_open_proposal_for`) and remotely (`receive_and_dispatch`), backed by negative security tests.
