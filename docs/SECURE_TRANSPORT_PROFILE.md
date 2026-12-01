# Secure Transport Profile — Selection Gate

Version: 0.5.1

DACT must use an established TLS 1.3 or QUIC/TLS 1.3 implementation. No custom cryptographic protocol
or primitive is permitted. The concrete library, version, platform support, trust-store integration,
certificate identity binding, revocation behavior and ALPN/application binding are selected by a
Phase 2 ADR after dependency and interoperability review.

Until selection is approved, no implementation may invent substitute cryptography or weaken identity
validation. The initial profile requires authenticated unicast transport before protected payload.

Acceptance: selected library/version is pinned; positive and negative certificate/identity tests,
downgrade tests and interoperability fixtures pass.
