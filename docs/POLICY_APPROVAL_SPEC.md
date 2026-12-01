# Policy Approval Binding Specification

Version: 0.5.1

An approval record for a high-risk operation binds to: approval ID, requesting actor, target resource,
immutable Feature Pack/adapter digest where applicable, requested capability set, operation parameters
digest, session/service scope, environment, expiry, policy version, approver identity and decision.

Any change to artifact digest, scope, operation parameters, policy version or expiry invalidates the
approval and requires a new decision. An approval is not transferable to another actor, artifact or
session unless explicitly specified by policy. Models and packs may request approval but cannot issue it.

Initial PoC: high-risk mutation remains disabled or proposal-only; this contract prepares a future
approval boundary and does not enable privileged network mutation.

Acceptance: altered digest, parameter, scope, actor or expired approval is rejected; proposal-only
operations cannot reach mutation handlers.
