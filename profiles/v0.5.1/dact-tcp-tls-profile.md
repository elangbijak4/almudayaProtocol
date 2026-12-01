# DACT TCP/TLS Profile 0.5

- ALPN: `dact/0.5`
- Transport: TCP unicast protected by TLS 1.3
- One authenticated transport connection = one DACT session
- TLS 1.2 and plaintext fallback: prohibited
- Application framing: 4-byte big-endian length + UTF-8 JSON envelope
- Maximum frame: 1,048,576 bytes
- Compression: disabled
- Multiplexing: disabled
- Discovery: separately configured UDP multicast; discovery does not authenticate
- QUIC: deferred
- Crypto: use established TLS implementation; no custom cryptographic protocol

Exact TLS crate, version, trust-store integration and platform support remain an explicit dependency-selection gate.
