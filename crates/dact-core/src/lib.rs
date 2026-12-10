//! DACT core identifiers, role dimensions, configuration, error model, and audit records.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use thiserror::Error;
use uuid::Uuid;

pub const PROTOCOL_VERSION: &str = "0.5";
pub const ALPN_PROTOCOL: &[u8] = b"dact/0.5";
pub const MAX_FRAME_BYTES: usize = 1_048_576;
pub const MAX_QUEUE_ITEMS_DEFAULT: usize = 256;
pub const DEFAULT_CRL_MAX_AGE_SECS: u64 = 86_400;

macro_rules! uuid_id {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// Create a new random v4 identifier.
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// Format in canonical lowercase hyphenated UUID representation.
            pub fn to_canonical(&self) -> String {
                self.0.hyphenated().to_string()
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0.hyphenated())
            }
        }
    };
}

uuid_id!(HarnessId, "Stable local/peer Agent Harness identity.");
uuid_id!(
    SessionId,
    "Unique DACT session identifier bound 1:1 to a TLS connection."
);
uuid_id!(MessageId, "Unique DACT protocol envelope identifier.");
uuid_id!(
    CorrelationId,
    "Correlation identifier linking requests, votes, and responses."
);
uuid_id!(ProposalId, "Unique topology consensus proposal identifier.");
uuid_id!(TopologyId, "Unique overlay topology manifest identifier.");

impl HarnessId {
    /// Canonical DACT URI SAN identity form (`urn:dact:agent:<UUID>`).
    pub fn to_uri_san(&self) -> String {
        format!("urn:dact:agent:{}", self.0.hyphenated())
    }

    /// Parse strictly from `urn:dact:agent:<UUID>`.
    pub fn from_uri_san(uri: &str) -> Result<Self, DactError> {
        let raw = uri
            .strip_prefix("urn:dact:agent:")
            .ok_or_else(|| DactError::Authentication("missing urn:dact:agent prefix".into()))?;
        let uuid = Uuid::parse_str(raw)
            .map_err(|_| DactError::Authentication("malformed agent UUID in URI SAN".into()))?;
        Ok(Self(uuid))
    }
}

/// Session-establishment connection role (distinct from service and transfer roles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HandshakeRole {
    Initiator,
    Responder,
}

/// Contextual interaction role per session/operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServiceRole {
    Requester,
    ServiceProvider,
    Peer,
}

/// Per-frame directional role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TransferRole {
    Sender,
    Receiver,
}

/// Trust state of a discovered or authenticated peer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TrustStatus {
    UnverifiedCandidate,
    TrustedAuthenticated,
    Quarantined,
    Revoked,
}

/// Verified identity attributes extracted after mutual TLS authentication.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerIdentity {
    pub harness_id: HarnessId,
    pub certificate_fingerprint: String,
    pub uri_san: String,
    pub capabilities: BTreeSet<String>,
    pub trust_status: TrustStatus,
}

/// Lifecycle states of the local Agent Harness runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HarnessState {
    Created,
    Configured,
    IdentityReady,
    ListeningOrConnecting,
    SessionActive,
    Draining,
    Stopped,
}

/// Deterministic lifecycle states of a single DACT session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionState {
    Connecting,
    TlsAuthenticated,
    HandshakeNegotiating,
    Active,
    Closing,
    Closed,
}

/// Unified error type across the DACT workspace with safe peer-facing error codes.
#[derive(Debug, Error)]
pub enum DactError {
    #[error("configuration error: {0}")]
    InvalidConfig(String),
    #[error("invalid protocol input: {0}")]
    InvalidProtocol(String),
    #[error("unsupported version or message type: {0}")]
    Unsupported(String),
    #[error("authentication failure: {0}")]
    Authentication(String),
    #[error("authorization denied: {0}")]
    Unauthorized(String),
    #[error("stale topology epoch: {0}")]
    StaleEpoch(String),
    #[error("duplicate or invalid vote: {0}")]
    InvalidVote(String),
    #[error("quorum not reached: {0}")]
    QuorumNotReached(String),
    #[error("validation failure: {0}")]
    Validation(String),
    #[error("operation timed out: {0}")]
    Timeout(String),
    #[error("resource capacity exceeded: {0}")]
    CapacityExceeded(String),
    #[error("proposal already in progress: {0}")]
    ProposalInProgress(String),
    #[error("runtime failure: {0}")]
    Runtime(String),
}

impl DactError {
    /// Stable, secret-free error code suitable for peer-facing ERROR frames.
    pub fn error_code(&self) -> &'static str {
        match self {
            Self::InvalidConfig(_) => "INVALID_CONFIG",
            Self::InvalidProtocol(_) => "INVALID_PROTOCOL",
            Self::Unsupported(_) => "UNSUPPORTED",
            Self::Authentication(_) => "AUTHENTICATION_FAILED",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::StaleEpoch(_) => "STALE_EPOCH",
            Self::InvalidVote(_) => "INVALID_VOTE",
            Self::QuorumNotReached(_) => "QUORUM_NOT_REACHED",
            Self::Validation(_) => "VALIDATION_FAILED",
            Self::Timeout(_) => "TIMEOUT",
            Self::CapacityExceeded(_) => "CAPACITY_EXCEEDED",
            Self::ProposalInProgress(_) => "PROPOSAL_IN_PROGRESS",
            Self::Runtime(_) => "INTERNAL_ERROR",
        }
    }

    /// Redacted message safe to log or return without leaking key/certificate bytes.
    pub fn safe_peer_message(&self) -> String {
        self.error_code().to_owned()
    }
}

/// Fail-closed runtime configuration for an Agent Harness instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarnessConfig {
    pub harness_id: HarnessId,
    /// UDP multicast discovery is opt-in and disabled by default.
    pub discovery_enabled: bool,
    /// Listener binding is opt-in and disabled by default.
    pub listener_enabled: bool,
    pub bind_address: Option<String>,
    /// Mandatory default-deny policy enforcement.
    pub default_deny: bool,
    pub max_inbound_sessions: usize,
    pub max_outbound_sessions: usize,
    pub max_queue_items_per_session: usize,
    pub max_frame_bytes: usize,
    pub handshake_timeout_ms: u64,
    pub session_idle_timeout_ms: u64,
    pub crl_max_age_secs: u64,
    pub capabilities: BTreeSet<String>,
}

impl HarnessConfig {
    /// Safe PoC baseline configuration with opt-in networking and fail-closed defaults.
    pub fn safe_default(harness_id: HarnessId) -> Self {
        let mut capabilities = BTreeSet::new();
        capabilities.insert("dact/0.5".to_owned());
        capabilities.insert("data/v1".to_owned());
        capabilities.insert("topology-consensus/v1".to_owned());
        Self {
            harness_id,
            discovery_enabled: false,
            listener_enabled: false,
            bind_address: None,
            default_deny: true,
            max_inbound_sessions: 16,
            max_outbound_sessions: 16,
            max_queue_items_per_session: MAX_QUEUE_ITEMS_DEFAULT,
            max_frame_bytes: MAX_FRAME_BYTES,
            handshake_timeout_ms: 5_000,
            session_idle_timeout_ms: 60_000,
            crl_max_age_secs: DEFAULT_CRL_MAX_AGE_SECS,
            capabilities,
        }
    }

    /// Strict startup validation enforcing fail-closed bounds.
    pub fn validate(&self) -> Result<(), DactError> {
        if !self.default_deny {
            return Err(DactError::InvalidConfig(
                "default_deny must remain enabled".into(),
            ));
        }
        if self.listener_enabled && self.bind_address.as_deref().unwrap_or("").is_empty() {
            return Err(DactError::InvalidConfig(
                "listener_enabled requires bind_address".into(),
            ));
        }
        if self.max_inbound_sessions == 0 || self.max_outbound_sessions == 0 {
            return Err(DactError::InvalidConfig(
                "inbound and outbound session limits must be > 0".into(),
            ));
        }
        if self.max_queue_items_per_session == 0 {
            return Err(DactError::InvalidConfig(
                "queue limit per session must be > 0".into(),
            ));
        }
        if self.max_frame_bytes == 0 || self.max_frame_bytes > MAX_FRAME_BYTES {
            return Err(DactError::InvalidConfig(
                "max_frame_bytes must be within 1..=1_048_576".into(),
            ));
        }
        if self.handshake_timeout_ms == 0 || self.crl_max_age_secs == 0 {
            return Err(DactError::InvalidConfig(
                "timeouts and CRL max age must be > 0".into(),
            ));
        }
        Ok(())
    }
}

/// Severity classification for structured audit events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AuditSeverity {
    Info,
    Warn,
    Error,
    SecurityCritical,
}

/// Secret-safe structured audit record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub event_id: MessageId,
    pub timestamp_unix_ms: u64,
    pub severity: AuditSeverity,
    pub event_type: String,
    pub harness_id: HarnessId,
    pub session_id: Option<SessionId>,
    pub proposal_id: Option<ProposalId>,
    pub topology_epoch: Option<u64>,
    pub correlation_id: Option<CorrelationId>,
    pub outcome: String,
    pub safe_details: serde_json::Map<String, serde_json::Value>,
}

/// Thread-safe bounded audit sink that filters secret-looking keys/markers.
#[derive(Debug, Clone)]
pub struct AuditLog {
    max_events: usize,
    events: Arc<Mutex<Vec<AuditEvent>>>,
}

impl AuditLog {
    pub fn new(max_events: usize) -> Self {
        Self {
            max_events: max_events.max(16),
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn record(&self, mut event: AuditEvent) {
        sanitize_details(&mut event.safe_details);
        let mut guard = self.events.lock().unwrap_or_else(|e| e.into_inner());
        if guard.len() >= self.max_events {
            guard.remove(0);
        }
        guard.push(event);
    }

    pub fn snapshot(&self) -> Vec<AuditEvent> {
        self.events
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

fn sanitize_details(details: &mut serde_json::Map<String, serde_json::Value>) {
    const FORBIDDEN_SUBSTRINGS: &[&str] = &[
        "private_key",
        "secret",
        "password",
        "token",
        "BEGIN PRIVATE KEY",
    ];
    let keys: Vec<String> = details.keys().cloned().collect();
    for key in keys {
        let lower = key.to_ascii_lowercase();
        let value_str = details
            .get(&key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if FORBIDDEN_SUBSTRINGS.iter().any(|s| {
            lower.contains(&s.to_ascii_lowercase()) || value_str.contains(&s.to_ascii_lowercase())
        }) {
            details.insert(key, serde_json::Value::String("[REDACTED]".to_owned()));
        }
    }
}

/// Current UNIX epoch milliseconds.
pub fn now_unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harness_uri_san_round_trip_and_validation() {
        let id = HarnessId::new();
        let uri = id.to_uri_san();
        assert!(uri.starts_with("urn:dact:agent:"));
        assert_eq!(HarnessId::from_uri_san(&uri).unwrap(), id);
        assert!(HarnessId::from_uri_san("https://example.com").is_err());
        assert!(HarnessId::from_uri_san("urn:dact:agent:not-a-uuid").is_err());
    }

    #[test]
    fn config_rejects_disabled_default_deny_or_missing_bind_address() {
        let id = HarnessId::new();
        let mut cfg = HarnessConfig::safe_default(id);
        assert!(cfg.validate().is_ok());

        cfg.default_deny = false;
        assert!(cfg.validate().is_err());

        let mut cfg2 = HarnessConfig::safe_default(id);
        cfg2.listener_enabled = true;
        cfg2.bind_address = None;
        assert!(cfg2.validate().is_err());
    }

    #[test]
    fn audit_log_redacts_secrets() {
        let log = AuditLog::new(32);
        let mut details = serde_json::Map::new();
        details.insert("private_key_pem".into(), "secret-data".into());
        details.insert("peer".into(), "ok".into());
        log.record(AuditEvent {
            event_id: MessageId::new(),
            timestamp_unix_ms: 1,
            severity: AuditSeverity::Info,
            event_type: "TEST".into(),
            harness_id: HarnessId::new(),
            session_id: None,
            proposal_id: None,
            topology_epoch: None,
            correlation_id: None,
            outcome: "RECORDED".into(),
            safe_details: details,
        });
        let snap = log.snapshot();
        assert_eq!(snap.len(), 1);
        assert_eq!(snap[0].safe_details["private_key_pem"], "[REDACTED]");
        assert_eq!(snap[0].safe_details["peer"], "ok");
    }
}
