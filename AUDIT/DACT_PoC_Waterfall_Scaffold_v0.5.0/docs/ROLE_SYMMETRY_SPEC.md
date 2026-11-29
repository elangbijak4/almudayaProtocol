# Role-Symmetric Agent Harness Specification

## Objective
Define one Agent Harness architecture that can initiate outbound sessions and accept
inbound sessions. Client/server labels are contextual roles, not permanent agent identities.

## Role dimensions (must remain distinct)
- Initiator / responder: per handshake or session-establishment attempt.
- Requester / service provider: per service interaction or transaction.
- Sender / receiver: per stream direction or message flow.

A Harness may be an initiator in one session, responder in another, service requester in
one transaction, and service provider in another. A full-duplex session may carry flows
in both directions.

## Required architectural boundaries
- Shared identity, policy, peer directory, capability registry and session manager.
- Connector and listener runtimes are both supported by the Harness contract.
- Listener reachability depends on NAT, firewall, addressing, relay and deployment policy.
- Role assignment never grants permissions. Authorization is independent.
- Session state and credentials remain isolated across peers and sessions.

## Proposed API shape (illustrative only)
`connect(peer) -> Session`
`listen(endpoint_policy) -> Listener`
`request(session, service, payload) -> Response`
`expose(service_instance, policy) -> ServiceHandle`

## Acceptance criteria for later implementation
1. The same Harness binary can initiate and accept sessions when deployment permits.
2. A peer may hold different roles concurrently across sessions.
3. Role changes do not alter identity or elevate privileges.
4. Session tests prove isolation and full-duplex behavior where supported.
