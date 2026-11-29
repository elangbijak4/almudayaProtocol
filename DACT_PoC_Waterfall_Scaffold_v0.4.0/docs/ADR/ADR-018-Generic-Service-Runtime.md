# ADR-018: Generic Service Runtime

- Status: Proposed
- Context: Traditional service emulation must be extensible without a hard-coded service catalogue.
- Decision: Add a generic DACT Service Runtime contract and crate boundary. Service type details
  live in Feature Packs and approved adapters.
- Consequences: Core owns generic lifecycle/dispatch abstractions, not hard-coded HTTP/SMTP/etc.
  Protocol compatibility must be declared and tested.
