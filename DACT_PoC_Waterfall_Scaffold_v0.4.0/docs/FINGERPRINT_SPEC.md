# Communication Fingerprint (CF) Specification

CF describes a communication session/profile; DTF describes an overlay topology. They are related but distinct.

CF may contain profile ID/version, context class, negotiated transport/framing/codec, dependency versions/hashes, validation status, metrics summary, timestamps and secure artifact references.

Never store secrets, session keys, credentials or private payloads. Reuse requires revalidation of identity, policy, dependency provenance and current network compatibility.
