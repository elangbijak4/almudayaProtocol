# TLS Feature Policy — DACT v0.5.1

The approved TLS baseline is TLS 1.3 only. The workspace dependency declarations disable crate default features and enable only Rustls `std` + `aws_lc_rs`, and tokio-rustls `aws_lc_rs`. This avoids accidentally enabling the `tls12` feature through defaults. The runtime must construct an explicit protocol-version configuration using TLS 1.3 only and set ALPN to the single protocol identifier `dact/0.5`.

Do not enable early data/0-RTT, compression, TLS 1.2, custom verifiers, anonymous clients, or fallback plaintext. Do not enable the Rustls `prefer-post-quantum` feature in this baseline without a separate ADR and interoperability test plan.

`aws-lc-rs` is the selected provider direction, not a FIPS certification claim. No compliance certification is implied.
