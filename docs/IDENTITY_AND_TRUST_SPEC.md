# Identity and Trust Provisioning Specification

Version: 0.5.1 — controlled-LAN PoC profile

## Authority and enrollment
The operator provisions each Harness identity and trust material before it joins the test network.
The initial PoC does not use unauthenticated trust-on-first-use or automatic enrollment from a beacon.
An identity record binds a stable Harness ID to a public-key/certificate identity and deployment metadata.

## Trust roots and validation
Trust anchors are provisioned out-of-band by the operator. The selected secure transport library
performs certificate-chain and peer-name/identity validation. The implementation must document the
exact library, version, configuration and trust-store format before Phase 2 detailed design.

## Rotation and revocation
Credential rotation is operator initiated. Revocation is represented in local trust policy and must
prevent new sessions. The baseline does not promise instantaneous revocation across disconnected
hosts; the refresh/propagation interval must be configured and measured. A peer with stale or unknown
revocation state is rejected for security-sensitive operations unless policy explicitly permits a
bounded, documented grace mode.

## Secret handling
Private keys remain in OS-protected local storage or an approved secret store. They are never placed
in Feature Packs, manifests, CF/DTF, logs or model context. Key export is prohibited by default.

## Acceptance
Unknown, expired, wrong-identity, malformed and revoked peer credentials fail closed. Rotation accepts
the new credential and rejects the old one after the configured cutover. No beacon alone creates trust.
