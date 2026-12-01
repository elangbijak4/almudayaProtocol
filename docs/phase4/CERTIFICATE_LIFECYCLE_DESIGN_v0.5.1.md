# DACT Certificate Lifecycle Design v0.5.1

- Status: **PROPOSED — OWNER APPROVAL REQUIRED**
- Applies to: initial TCP/TLS 1.3 session profile
- Security principle: certificate authentication establishes a cryptographic peer identity; it does not itself grant application permissions.

## 1. PKI trust model

Use a private DACT trust domain for the controlled-LAN PoC. Recommended hierarchy:

1. Offline Root CA: generated and held outside the running Harness fleet; used only to sign/rotate Issuing CA certificates.
2. Issuing CA: operator-controlled, access-restricted; signs endpoint CSRs. It is not embedded as a private key in DACT Harness.
3. Harness endpoint keypair: generated locally on the endpoint; private key never leaves that endpoint. The endpoint submits a CSR to the operator/CA workflow.
4. Trust bundle: explicit Root CA (or approved intermediate chain) distributed through an authenticated out-of-band operator process.

For a small isolated PoC, a single operator-managed CA may be used temporarily, but root/issuer separation remains the target model. Discovery beacons never distribute trust anchors and never establish trust.

## 2. Certificate profile

Each Harness has a stable, globally unique Agent ID independent of IP address, hostname, process ID, or certificate serial number. Bind it in a URI Subject Alternative Name using the canonical form `urn:dact:agent:<UUID>`. Do not use Common Name as the identity source.

Required profile constraints:
- X.509 v3; unique serial number; issuer chain to configured DACT trust anchor.
- SAN URI with exactly one canonical DACT Agent identity for the initial profile.
- EKU includes both `clientAuth` and `serverAuth`, because a Harness may initiate and accept sessions under the role-symmetric architecture.
- Key Usage appropriate to the selected TLS authentication key type; reject certificates with incompatible KU/EKU.
- Basic Constraints `CA:FALSE`; path validation and validity period required.
- Subject fields are informational; authorization must use the validated SAN identity plus policy and trust-domain context.
- No private key material in logs, configuration exports, Communication Fingerprints, or diagnostic bundles.

The final key algorithm/size profile must be confirmed against Rustls provider support and interoperability tests before implementation freeze.

## 3. Issuance and enrollment

1. Operator provisions a stable Agent ID and enrollment authorization out-of-band.
2. Harness creates its keypair locally in an approved key store.
3. Harness creates CSR containing the requested SAN URI and intended EKUs; it sends only the CSR through an authenticated enrollment workflow.
4. Issuing CA verifies operator authorization, uniqueness, requested identity, and deployment scope before signing.
5. Operator returns certificate chain and current trust/revocation material over authenticated distribution.
6. Harness validates chain, identity, key match, profile, and validity before activation.
7. Enrollment event is audited without recording private keys or enrollment secrets.

No self-enrollment based solely on network discovery. No automatic trust-on-first-use in the baseline.

## 4. Lifecycle states

`UNENROLLED → KEY_GENERATED → CSR_PENDING → ISSUED → ACTIVE → RENEWAL_PENDING → ROTATING → ACTIVE_NEW / RETIRING_OLD → EXPIRED`

Exceptional states: `REVOKED`, `SUSPENDED`, `QUARANTINED`, `KEY_COMPROMISED`. Revoked/compromised identities must fail closed for new sessions.

## 5. Renewal and rotation

Proposed PoC policy (tunable by deployment profile): certificate validity 30 days; begin renewal at 20 days elapsed (approximately one-third of validity remaining); renewal jitter to avoid synchronized requests. These are operational defaults for the lab, not universal security constants.

Rotation procedure:
1. Generate a new keypair locally (prefer new key on rotation).
2. Enroll a new CSR for the same Agent ID.
3. Validate new chain and profile before activation.
4. Atomically publish a new TLS credential generation.
5. New handshakes use the new certificate; existing sessions may drain according to session policy.
6. Retain old certificate only during a bounded overlap window needed for controlled transition; never retain old private key longer than required.
7. Remove old credential and record completion.

A rotation must not change Agent ID. If identity ownership changes, treat it as re-enrollment with explicit operator approval.

## 6. Revocation and trust-store freshness

For the initial controlled-LAN PoC, use operator-distributed, signed CRLs and versioned trust bundles. Rustls supports configuring CRLs through its WebPKI verifier path; configuration must be explicitly built with the CRL set rather than assuming root-store validation automatically enforces revocation.

- Revocation reasons include key compromise, endpoint retirement, identity reassignment, and policy violation.
- Revocation distribution is authenticated and versioned; store issuer, CRL number, `thisUpdate`, `nextUpdate`, and bundle version.
- Proposed maximum CRL age: 24 hours for the lab profile. If revocation material is absent, invalid, or older than policy permits, fail closed for new sessions. Existing sessions are subject to an explicit emergency-termination policy.
- No OCSP dependency in the initial PoC. Revisit only if online status infrastructure is introduced.
- CRL processing and actual rejection behavior must be tested against the selected Rustls version; a design statement is not evidence of enforcement.

## 7. Expiry and clock handling

- Validate certificate validity at every handshake.
- Monitor system clock synchronization; define an allowed clock-skew budget in configuration and tests.
- Never extend certificate validity locally or ignore `notBefore`/`notAfter`.
- If renewal fails, alert before expiry; after expiry, reject new sessions. Existing sessions may continue only until their configured session reauthentication/drain policy; they must not be silently treated as newly authenticated.

## 8. Key storage

- Production-like deployment: OS key store, TPM, HSM, or platform secret provider where available.
- PoC fallback: per-user restricted file with strict permissions and encrypted disk; never commit key files to Git.
- Key access limited to Harness process identity; avoid command-line arguments and environment variables for private key contents.
- Zeroize transient secret buffers where feasible; minimize copies.
- Back up CA keys under offline operator controls; do not back up endpoint private keys by default.

## 9. Identity and authorization separation

Handshake pipeline: TLS certificate chain validation → SAN URI extraction → canonical Agent ID parsing → trust-domain lookup → peer status check (active/not revoked) → policy authorization for requested operation. A valid certificate is necessary but not sufficient. Capability claims from discovery or certificates do not grant permissions.

## 10. Operational audit events

Record: enrollment requested/approved/denied, certificate issued, activation, renewal, rotation start/success/failure, revocation, trust bundle update, CRL freshness failure, expiry warning, invalid certificate rejection, identity mismatch. Record certificate serial/fingerprint and Agent ID where safe; never record private keys, tokens, or full sensitive payloads.

## 11. Failure matrix

| Condition | Required behavior |
|---|---|
| Unknown issuer / invalid chain | Reject handshake |
| SAN missing, malformed, or ambiguous | Reject handshake |
| EKU/KU incompatible | Reject handshake |
| Expired / not-yet-valid certificate | Reject handshake |
| Revoked certificate | Reject new handshake; apply emergency session policy |
| CRL missing/stale/invalid | Fail closed for new sessions |
| New certificate invalid during rotation | Keep old valid credential only until its own expiry/revocation; abort activation |
| Both old and new credentials invalid | Disable listener/client session establishment and alert |
| Agent ID already enrolled elsewhere | Require explicit operator resolution; do not silently reassign |

## 12. Required tests

Positive: valid chain, valid SAN identity, dual EKU, renewal, overlap rotation, trust bundle update. Negative: untrusted CA, revoked serial, stale CRL, expired/not-yet-valid cert, wrong SAN, duplicate identity, wrong EKU/KU, corrupted trust bundle, key/certificate mismatch, failed rotation, clock skew, and compromised-key emergency response.
