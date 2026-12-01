# PKI and Certificate Lifecycle Acceptance Matrix v0.5.1

Status: test design only. No CA, certificate, or runtime verifier has been implemented or tested.

| ID | Scenario | Expected result |
|---|---|---|
| PKI-01 | Valid chain, valid time, trusted issuer, correct URI SAN and both EKUs | Accept TLS peer authentication |
| PKI-02 | Untrusted root or intermediate | Reject |
| PKI-03 | Expired or not-yet-valid leaf | Reject |
| PKI-04 | URI SAN absent or malformed | Reject |
| PKI-05 | URI SAN agent UUID differs from HELLO agent_id | Reject application identity binding |
| PKI-06 | Missing required clientAuth/serverAuth EKU for connection role | Reject |
| PKI-07 | Revoked serial present in valid signed CRL | Reject new session |
| PKI-08 | CRL signature invalid | Reject new session (fail closed) |
| PKI-09 | CRL missing or older than 24 hours | Reject new session (fail closed) |
| PKI-10 | CRL issuer does not match issuing CA | Reject |
| PKI-11 | CSR subject requests unauthorized agent identity | Deny issuance |
| PKI-12 | CSR public key weak/unsupported or malformed | Deny issuance |
| PKI-13 | Renewal before day 20 | Permit only under explicit operator policy; no identity change |
| PKI-14 | Renewal at/after day 20 | Issue replacement after authorization |
| PKI-15 | Rotation overlap | New cert accepted; old cert remains until explicit retirement/revocation |
| PKI-16 | Emergency revocation | New sessions rejected; active sessions terminated within defined response objective |
| PKI-17 | Private key export attempt | Prohibited by operational policy; platform key protection evaluated |
| PKI-18 | Clock skew / unavailable trusted time | Fail closed for certificate validity and CRL freshness checks |

## Lifecycle states
`KEY_GENERATED → CSR_PENDING → ISSUED → ACTIVE → RENEWAL_PENDING → REPLACED → RETIRED`

Exceptional states: `REJECTED`, `EXPIRED`, `REVOKED`, `COMPROMISED`. Transitions require an auditable operator/CA action.

## Operational constraints
- Root CA key remains offline and is not present on Harness hosts.
- Issuing CA key is access-controlled and preferably hardware-protected; PoC must document any software-key exception.
- Harness private keys are generated locally and are never included in CSR or logs.
- CSR enrollment is authenticated and separately authorized; possession of a valid network connection is not sufficient.
- Trust bundle and CRL updates are versioned, signature-verified, atomic, and rollback-protected.
- Certificate serial, issuer, fingerprint, validity, and identity may be audited; private keys and secret material must never be logged.
- Active-session revocation behavior must be explicit; rejecting only future handshakes is insufficient for emergency compromise response.
