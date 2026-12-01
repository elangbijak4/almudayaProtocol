# ADR-027 — DACT Certificate Lifecycle

- Status: **APPROVED BY PROJECT OWNER — 2026-11-30**
- Date: 2026-11-30

## Binding decision
Use an operator-managed private DACT trust domain. Endpoint keys are generated locally; enrollment is CSR-based and operator-authorized. Bind Harness identity through one canonical URI SAN `urn:dact:agent:<UUID>`, not Common Name. Certificates include both clientAuth and serverAuth EKUs because Harness roles are contextual. Use versioned trust bundles and signed CRLs for the initial controlled-LAN PoC. Missing, invalid, or policy-stale revocation data fails closed for new sessions.

Proposed lab defaults: 30-day certificate validity, renewal initiated after 20 days, CRL maximum age 24 hours. These values are approved as initial controlled-LAN PoC policy defaults, not universal recommendations; implementation must make them configurable within a bounded policy. No OCSP in the initial profile.

## Consequences
Trust and authorization remain separate. Operator enrollment and CRL distribution add operational work but avoid trust-on-first-use and automatic peer trust.

## Conditions before binding the decision
Validate SAN/EKU profile with Rustls and independent certificate tooling; test issuance, renewal, rotation, revocation, stale CRL, expiry, key compromise, and emergency session termination.


## Owner approval
Approved without additional notes on 2026-11-30. The private-PKI, CSR enrollment, URI SAN, dual-EKU, trust-bundle, and signed-CRL approach is binding for the initial PoC. The lifecycle validation conditions above remain mandatory evidence gates.
