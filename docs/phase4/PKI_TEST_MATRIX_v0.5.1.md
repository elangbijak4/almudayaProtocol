# PKI and mTLS Test Matrix — DACT v0.5.1

| Test | Expected result |
|---|---|
| Trusted chain, correct URI SAN, both EKUs, current validity | Accept TLS peer; then perform separate authorization |
| Missing client certificate | Reject handshake |
| Unknown CA / wrong trust bundle | Reject handshake |
| Expired or not-yet-valid leaf | Reject handshake |
| Missing required EKU | Reject handshake |
| Missing or malformed DACT URI SAN | Reject DACT identity binding |
| Multiple DACT URI SAN values | Reject as ambiguous |
| Revoked leaf in valid CRL | Reject new handshake |
| Missing/stale/invalid-signature/wrong-issuer CRL | Fail closed for new handshake |
| Renewal before expiry | Issue replacement without changing AgentId |
| Rotation overlap | New sessions use new cert; old cert retires after bounded overlap |
| Compromised key / emergency revocation | Reject new sessions and terminate mapped active sessions |
| Trust bundle rollback to older version | Reject via monotonic version / anti-rollback policy |
| Clock skew beyond configured bound | Reject or quarantine according to explicit clock policy; never silently skip validity checks |

Tests must cover both directions: server validates client certificate and client validates server certificate. Test fixtures may use `rcgen`; production CA operations remain outside Harness runtime.
