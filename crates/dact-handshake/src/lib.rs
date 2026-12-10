//! Deterministic single-handshake baseline contract establishment for DACT sessions.
//!
//! Handshake executes once per authenticated TCP/TLS 1.3 connection (`ADR-028`) and
//! binds both Harness identities, capabilities, and protocol version into a stable
//! `baseline_contract_hash`. Subsequent topology consensus rounds do NOT repeat handshake.

use dact_core::{now_unix_ms, DactError, HandshakeRole, HarnessId, SessionId, PROTOCOL_VERSION};
use dact_protocol::{Envelope, MessageType};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelloPayload {
    pub harness_id: Uuid,
    pub role: HandshakeRole,
    pub alpn: String,
    pub nonce_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthResultPayload {
    pub accepted: bool,
    pub peer_harness_id: Uuid,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityExchangePayload {
    pub capabilities: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionEstablishedPayload {
    pub session_id: Uuid,
    pub baseline_contract_hash: String,
    pub negotiated_capabilities: BTreeSet<String>,
}

/// Established baseline contract bound once per session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaselineContract {
    pub session_id: SessionId,
    pub local_id: HarnessId,
    pub remote_id: HarnessId,
    pub negotiated_capabilities: BTreeSet<String>,
    pub contract_hash: String,
}

pub fn compute_contract_hash(
    session_id: SessionId,
    a: HarnessId,
    b: HarnessId,
    capabilities: &BTreeSet<String>,
) -> String {
    let (min_id, max_id) = if a.to_canonical() <= b.to_canonical() {
        (a.to_canonical(), b.to_canonical())
    } else {
        (b.to_canonical(), a.to_canonical())
    };
    let caps: Vec<&str> = capabilities.iter().map(String::as_str).collect();
    let transcript = format!(
        "{PROTOCOL_VERSION}|{}|{min_id}|{max_id}|{}",
        session_id,
        caps.join(",")
    );
    let digest = Sha256::digest(transcript.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn build_hello(local_id: HarnessId, role: HandshakeRole) -> Result<Envelope, DactError> {
    let payload = HelloPayload {
        harness_id: local_id.0,
        role,
        alpn: "dact/0.5".to_owned(),
        nonce_hex: format!("{:032x}", Uuid::new_v4().as_u128()),
    };
    Envelope::from_payload(MessageType::Hello, now_unix_ms(), None, None, &payload)
}

pub fn build_auth_result(
    accepted: bool,
    peer_id: HarnessId,
    reason: impl Into<String>,
) -> Result<Envelope, DactError> {
    let payload = AuthResultPayload {
        accepted,
        peer_harness_id: peer_id.0,
        reason: reason.into(),
    };
    Envelope::from_payload(MessageType::AuthResult, now_unix_ms(), None, None, &payload)
}

pub fn build_capability_exchange(
    session_id: SessionId,
    capabilities: &BTreeSet<String>,
) -> Result<Envelope, DactError> {
    let payload = CapabilityExchangePayload {
        capabilities: capabilities.clone(),
    };
    Envelope::from_payload(
        MessageType::CapabilityExchange,
        now_unix_ms(),
        Some(session_id),
        None,
        &payload,
    )
}

pub fn build_session_established(contract: &BaselineContract) -> Result<Envelope, DactError> {
    let payload = SessionEstablishedPayload {
        session_id: contract.session_id.0,
        baseline_contract_hash: contract.contract_hash.clone(),
        negotiated_capabilities: contract.negotiated_capabilities.clone(),
    };
    Envelope::from_payload(
        MessageType::SessionEstablished,
        now_unix_ms(),
        Some(contract.session_id),
        None,
        &payload,
    )
}

/// Deterministic intersection requiring at least `"dact/0.5"`.
pub fn intersect_capabilities(
    local: &BTreeSet<String>,
    remote: &BTreeSet<String>,
) -> Result<BTreeSet<String>, DactError> {
    let intersection: BTreeSet<String> = local.intersection(remote).cloned().collect();
    if !intersection.contains("dact/0.5") {
        return Err(DactError::Validation(
            "missing mandatory dact/0.5 capability overlap".into(),
        ));
    }
    Ok(intersection)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_intersection_and_contract_hash_are_deterministic() {
        let mut a_caps = BTreeSet::new();
        a_caps.insert("dact/0.5".into());
        a_caps.insert("data/v1".into());
        let mut b_caps = BTreeSet::new();
        b_caps.insert("dact/0.5".into());
        b_caps.insert("topology-consensus/v1".into());

        let overlap = intersect_capabilities(&a_caps, &b_caps).unwrap();
        assert_eq!(overlap.len(), 1);
        assert!(overlap.contains("dact/0.5"));

        let sid = SessionId::new();
        let h1 = HarnessId::new();
        let h2 = HarnessId::new();
        assert_eq!(
            compute_contract_hash(sid, h1, h2, &overlap),
            compute_contract_hash(sid, h2, h1, &overlap)
        );
    }
}
