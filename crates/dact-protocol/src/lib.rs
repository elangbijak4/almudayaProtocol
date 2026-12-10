//! DACT v0.5/v0.6 bounded frame codec, strict JSON syntax checks, and typed envelopes.

use base64::Engine;
use dact_core::{CorrelationId, DactError, MessageId, SessionId, PROTOCOL_VERSION};
use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fmt;
use uuid::Uuid;

pub const MAX_FRAME_BODY_BYTES: usize = dact_core::MAX_FRAME_BYTES;
pub const MAX_JSON_DEPTH: usize = 32;
pub const MAX_PAYLOAD_PROPERTIES: usize = 128;

const DUPLICATE_KEY_MARKER: &str = "__DACT_DUPLICATE_KEY_HEX__";
const EXCESSIVE_DEPTH_MARKER: &str = "__DACT_EXCESSIVE_JSON_DEPTH__";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    MissingPrefix,
    ZeroLength,
    Oversized { declared: usize, maximum: usize },
    Truncated { declared: usize, available: usize },
    TrailingBytes { expected: usize, actual: usize },
    InvalidUtf8,
    InvalidJson(String),
    DuplicateKey(String),
    ExcessiveDepth { maximum: usize },
}

impl fmt::Display for FrameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for FrameError {}

impl From<FrameError> for DactError {
    fn from(value: FrameError) -> Self {
        Self::InvalidProtocol(value.to_string())
    }
}

struct StrictValueSeed {
    depth: usize,
}

impl<'de> DeserializeSeed<'de> for StrictValueSeed {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(StrictValueVisitor { depth: self.depth })
    }
}

struct StrictValueVisitor {
    depth: usize,
}

impl<'de> Visitor<'de> for StrictValueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        serde_json::Number::from_f64(value)
            .map(Value::Number)
            .ok_or_else(|| E::custom("non-finite number"))
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        StrictValueSeed { depth: self.depth }.deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Value, A::Error> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(serde::de::Error::custom(EXCESSIVE_DEPTH_MARKER));
        }

        let mut values = Vec::new();
        while let Some(value) = sequence.next_element_seed(StrictValueSeed {
            depth: self.depth + 1,
        })? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(serde::de::Error::custom(EXCESSIVE_DEPTH_MARKER));
        }

        let mut values = Map::new();
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key.clone()) {
                let encoded_key = encode_hex(key.as_bytes());
                return Err(serde::de::Error::custom(format!(
                    "{DUPLICATE_KEY_MARKER}{encoded_key}__"
                )));
            }
            let value = map.next_value_seed(StrictValueSeed {
                depth: self.depth + 1,
            })?;
            values.insert(key, value);
        }
        Ok(Value::Object(values))
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16)? as u8;
            let low = (pair[1] as char).to_digit(16)? as u8;
            Some((high << 4) | low)
        })
        .collect()
}

fn classify_json_error(error: serde_json::Error) -> FrameError {
    let message = error.to_string();
    if message.contains(EXCESSIVE_DEPTH_MARKER) {
        return FrameError::ExcessiveDepth {
            maximum: MAX_JSON_DEPTH,
        };
    }

    if let Some(start) = message.find(DUPLICATE_KEY_MARKER) {
        let encoded_start = start + DUPLICATE_KEY_MARKER.len();
        if let Some(relative_end) = message[encoded_start..].find("__") {
            let encoded = &message[encoded_start..encoded_start + relative_end];
            if let Some(bytes) = decode_hex(encoded) {
                if let Ok(key) = String::from_utf8(bytes) {
                    return FrameError::DuplicateKey(key);
                }
            }
        }
    }

    FrameError::InvalidJson(message)
}

/// Validate UTF-8, nesting depth, duplicate keys, and trailing JSON tokens.
pub fn parse_json_strict(body: &[u8]) -> Result<Value, FrameError> {
    std::str::from_utf8(body).map_err(|_| FrameError::InvalidUtf8)?;
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    let value = StrictValueSeed { depth: 0 }
        .deserialize(&mut deserializer)
        .map_err(classify_json_error)?;
    deserializer
        .end()
        .map_err(|error| FrameError::InvalidJson(error.to_string()))?;
    Ok(value)
}

/// Decode and bound-check a 4-byte unsigned big-endian frame prefix prior to body allocation.
pub fn decode_length(prefix: [u8; 4]) -> Result<usize, FrameError> {
    let declared = u32::from_be_bytes(prefix) as usize;
    if declared == 0 {
        return Err(FrameError::ZeroLength);
    }
    if declared > MAX_FRAME_BODY_BYTES {
        return Err(FrameError::Oversized {
            declared,
            maximum: MAX_FRAME_BODY_BYTES,
        });
    }
    Ok(declared)
}

/// Decode one uint32-big-endian-length-prefixed JSON body.
pub fn decode_frame(frame: &[u8]) -> Result<Value, FrameError> {
    if frame.len() < 4 {
        return Err(FrameError::MissingPrefix);
    }
    let declared = decode_length([frame[0], frame[1], frame[2], frame[3]])?;
    let expected = 4usize.checked_add(declared).ok_or(FrameError::Oversized {
        declared,
        maximum: MAX_FRAME_BODY_BYTES,
    })?;
    if frame.len() < expected {
        return Err(FrameError::Truncated {
            declared,
            available: frame.len().saturating_sub(4),
        });
    }
    if frame.len() > expected {
        return Err(FrameError::TrailingBytes {
            expected,
            actual: frame.len(),
        });
    }

    parse_json_strict(&frame[4..])
}

/// Encode JSON bytes with the DACT uint32-big-endian length prefix.
pub fn encode_frame(body: &[u8]) -> Result<Vec<u8>, FrameError> {
    if body.is_empty() {
        return Err(FrameError::ZeroLength);
    }
    if body.len() > MAX_FRAME_BODY_BYTES {
        return Err(FrameError::Oversized {
            declared: body.len(),
            maximum: MAX_FRAME_BODY_BYTES,
        });
    }
    parse_json_strict(body)?;

    let length = u32::try_from(body.len()).map_err(|_| FrameError::Oversized {
        declared: body.len(),
        maximum: MAX_FRAME_BODY_BYTES,
    })?;
    let mut output = Vec::with_capacity(4 + body.len());
    output.extend_from_slice(&length.to_be_bytes());
    output.extend_from_slice(body);
    Ok(output)
}

/// Registered DACT v0.6 protocol message types matching `dact-envelope-v0.6.schema.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MessageType {
    Hello,
    AuthResult,
    CapabilityExchange,
    SessionEstablished,
    Ping,
    Pong,
    Close,
    Error,
    Data,
    TopologyPropose,
    TopologyCounterPropose,
    TopologyVote,
    TopologyCommit,
    TopologyAbort,
    TopologyAdopted,
    TopologyResync,
    EmergencyLocalAction,
    EmergencySharedPropose,
}

/// Canonical DACT protocol envelope matching `schemas/protocol/dact-envelope-v0.6.schema.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub protocol_version: String,
    pub message_id: Uuid,
    pub message_type: MessageType,
    pub sent_at_unix_ms: u64,
    pub session_id: Option<Uuid>,
    #[serde(default)]
    pub correlation_id: Option<Uuid>,
    pub payload: Map<String, Value>,
}

impl Envelope {
    /// Construct a new envelope for protocol `0.5`.
    pub fn new(
        message_type: MessageType,
        sent_at_unix_ms: u64,
        session_id: Option<SessionId>,
        correlation_id: Option<CorrelationId>,
        payload: Map<String, Value>,
    ) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION.to_owned(),
            message_id: MessageId::new().0,
            message_type,
            sent_at_unix_ms,
            session_id: session_id.map(|s| s.0),
            correlation_id: correlation_id.map(|c| c.0),
            payload,
        }
    }

    /// Construct an envelope from a serializable payload struct.
    pub fn from_payload<T: Serialize>(
        message_type: MessageType,
        sent_at_unix_ms: u64,
        session_id: Option<SessionId>,
        correlation_id: Option<CorrelationId>,
        payload: &T,
    ) -> Result<Self, DactError> {
        let value =
            serde_json::to_value(payload).map_err(|e| DactError::InvalidProtocol(e.to_string()))?;
        let map = value.as_object().cloned().ok_or_else(|| {
            DactError::InvalidProtocol("payload must serialize to JSON object".into())
        })?;
        let env = Self::new(
            message_type,
            sent_at_unix_ms,
            session_id,
            correlation_id,
            map,
        );
        env.validate()?;
        Ok(env)
    }

    /// Parse typed payload from `self.payload`.
    pub fn parse_payload<T: for<'de> Deserialize<'de>>(&self) -> Result<T, DactError> {
        serde_json::from_value(Value::Object(self.payload.clone()))
            .map_err(|e| DactError::InvalidProtocol(format!("invalid payload shape: {e}")))
    }

    /// Validate schema constraints (protocol version and payload property count cap).
    pub fn validate(&self) -> Result<(), DactError> {
        if self.protocol_version != PROTOCOL_VERSION {
            return Err(DactError::Unsupported(format!(
                "unsupported protocol_version {}",
                self.protocol_version
            )));
        }
        if self.payload.len() > MAX_PAYLOAD_PROPERTIES {
            return Err(DactError::InvalidProtocol(format!(
                "payload properties {} exceed maximum {}",
                self.payload.len(),
                MAX_PAYLOAD_PROPERTIES
            )));
        }
        Ok(())
    }
}

/// Strictly parse and validate a complete length-prefixed JSON body as a canonical DACT `Envelope`.
pub fn parse_envelope_body(body: &[u8]) -> Result<Envelope, DactError> {
    if body.is_empty() || body.len() > MAX_FRAME_BODY_BYTES {
        return Err(DactError::InvalidProtocol(
            "frame body outside bounds".into(),
        ));
    }
    let val = parse_json_strict(body)?;
    if !val.is_object() {
        return Err(DactError::InvalidProtocol(
            "top-level envelope JSON must be an object".into(),
        ));
    }
    let envelope: Envelope = serde_json::from_value(val)
        .map_err(|e| DactError::InvalidProtocol(format!("envelope schema error: {e}")))?;
    envelope.validate()?;
    Ok(envelope)
}

/// Decode a complete length-prefixed frame into a validated `Envelope`.
pub fn decode_envelope_frame(frame: &[u8]) -> Result<Envelope, DactError> {
    if frame.len() < 4 {
        return Err(FrameError::MissingPrefix.into());
    }
    let declared = decode_length([frame[0], frame[1], frame[2], frame[3]])?;
    let expected = 4usize
        .checked_add(declared)
        .ok_or_else(|| DactError::InvalidProtocol("frame length overflow".into()))?;
    if frame.len() < expected {
        return Err(FrameError::Truncated {
            declared,
            available: frame.len().saturating_sub(4),
        }
        .into());
    }
    if frame.len() > expected {
        return Err(FrameError::TrailingBytes {
            expected,
            actual: frame.len(),
        }
        .into());
    }
    parse_envelope_body(&frame[4..])
}

/// Encode a validated `Envelope` into JSON bytes (without the 4-byte length prefix).
pub fn encode_envelope_body(envelope: &Envelope) -> Result<Vec<u8>, DactError> {
    envelope.validate()?;
    let bytes =
        serde_json::to_vec(envelope).map_err(|e| DactError::InvalidProtocol(e.to_string()))?;
    if bytes.len() > MAX_FRAME_BODY_BYTES {
        return Err(DactError::InvalidProtocol(
            "encoded envelope exceeds 1 MiB".into(),
        ));
    }
    Ok(bytes)
}

/// Encode a validated `Envelope` with the 4-byte unsigned big-endian prefix.
pub fn encode_envelope_frame(envelope: &Envelope) -> Result<Vec<u8>, DactError> {
    let body = encode_envelope_body(envelope)?;
    Ok(encode_frame(&body)?)
}

/// Bounded application DATA payload encoded strictly with standard base64 (`encoding: "base64"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataPayload {
    pub encoding: String,
    pub content_type: String,
    pub data_b64: String,
}

/// Conservative raw payload cap leaving envelope JSON overhead inside 1 MiB.
pub const MAX_RAW_DATA_BYTES: usize = 700_000;

impl DataPayload {
    pub fn from_bytes(content_type: impl Into<String>, raw: &[u8]) -> Result<Self, DactError> {
        if raw.len() > MAX_RAW_DATA_BYTES {
            return Err(DactError::CapacityExceeded(format!(
                "DATA raw payload {} exceeds cap {}",
                raw.len(),
                MAX_RAW_DATA_BYTES
            )));
        }
        let encoded = base64::engine::general_purpose::STANDARD.encode(raw);
        Ok(Self {
            encoding: "base64".to_owned(),
            content_type: content_type.into(),
            data_b64: encoded,
        })
    }

    pub fn decode_bytes(&self) -> Result<Vec<u8>, DactError> {
        if self.encoding != "base64" {
            return Err(DactError::Unsupported(format!(
                "unsupported DATA encoding {}",
                self.encoding
            )));
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(self.data_b64.as_bytes())
            .map_err(|_| DactError::InvalidProtocol("invalid base64 DATA payload".into()))?;
        if bytes.len() > MAX_RAW_DATA_BYTES {
            return Err(DactError::CapacityExceeded(
                "decoded DATA payload exceeds cap".into(),
            ));
        }
        Ok(bytes)
    }
}

/// Structured peer-facing protocol ERROR payload (never includes secrets or key material).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrorPayload {
    pub code: String,
    pub detail: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(body: &[u8]) -> Vec<u8> {
        let mut output = (body.len() as u32).to_be_bytes().to_vec();
        output.extend_from_slice(body);
        output
    }

    fn nested_arrays(count: usize, leaf: &str) -> Vec<u8> {
        format!("{}{}{}", "[".repeat(count), leaf, "]".repeat(count)).into_bytes()
    }

    #[test]
    fn decodes_valid_json_frame() {
        assert_eq!(decode_frame(&frame(br#"{"ok":true}"#)).unwrap()["ok"], true);
    }

    #[test]
    fn rejects_missing_prefix() {
        assert_eq!(decode_frame(&[0, 0, 0]), Err(FrameError::MissingPrefix));
    }

    #[test]
    fn rejects_zero_length() {
        assert_eq!(decode_frame(&[0, 0, 0, 0]), Err(FrameError::ZeroLength));
    }

    #[test]
    fn rejects_oversized_before_body_read() {
        assert!(matches!(
            decode_frame(&[0, 0x10, 0, 1]),
            Err(FrameError::Oversized { .. })
        ));
    }

    #[test]
    fn rejects_truncated_body() {
        assert!(matches!(
            decode_frame(&[0, 0, 0, 5, b'{', b'}']),
            Err(FrameError::Truncated { .. })
        ));
    }

    #[test]
    fn rejects_trailing_bytes() {
        assert!(matches!(
            decode_frame(&[0, 0, 0, 2, b'{', b'}', 0]),
            Err(FrameError::TrailingBytes { .. })
        ));
    }

    #[test]
    fn rejects_invalid_utf8() {
        assert_eq!(
            decode_frame(&[0, 0, 0, 2, 0xc3, 0x28]),
            Err(FrameError::InvalidUtf8)
        );
    }

    #[test]
    fn rejects_duplicate_object_keys_and_preserves_exact_key() {
        assert_eq!(
            decode_frame(&frame(br#"{"a":1,"a":2}"#)),
            Err(FrameError::DuplicateKey("a".to_owned()))
        );
    }

    #[test]
    fn rejects_trailing_json_value() {
        assert!(matches!(
            decode_frame(&frame(b"{}{}")),
            Err(FrameError::InvalidJson(_))
        ));
    }

    #[test]
    fn rejects_nesting_at_33_containers() {
        let body = nested_arrays(MAX_JSON_DEPTH + 1, "0");
        assert!(matches!(
            decode_frame(&frame(&body)),
            Err(FrameError::ExcessiveDepth {
                maximum: MAX_JSON_DEPTH
            })
        ));
    }

    #[test]
    fn rejects_empty_containers_at_33_nesting() {
        let body = nested_arrays(MAX_JSON_DEPTH + 1, "");
        assert!(matches!(
            decode_frame(&frame(&body)),
            Err(FrameError::ExcessiveDepth {
                maximum: MAX_JSON_DEPTH
            })
        ));
    }

    #[test]
    fn accepts_nesting_at_exactly_32_containers() {
        let body = nested_arrays(MAX_JSON_DEPTH, "0");
        assert!(decode_frame(&frame(&body)).is_ok());
    }

    #[test]
    fn accepts_frame_body_at_exactly_one_mib() {
        let prefix = br#"{"x":""}"#;
        let padding_len = MAX_FRAME_BODY_BYTES - prefix.len();
        let mut body = Vec::with_capacity(MAX_FRAME_BODY_BYTES);
        body.extend_from_slice(br#"{"x":""}"#);
        body.splice(6..6, std::iter::repeat_n(b'a', padding_len));
        assert_eq!(body.len(), MAX_FRAME_BODY_BYTES);
        assert!(decode_frame(&frame(&body)).is_ok());
    }

    #[test]
    fn encode_round_trip() {
        let body = br#"{"protocol":"dact/0.5"}"#;
        let encoded = encode_frame(body).unwrap();
        assert_eq!(decode_frame(&encoded).unwrap()["protocol"], "dact/0.5");
    }

    #[test]
    fn encode_rejects_malformed_json() {
        assert!(matches!(
            encode_frame(b"{"),
            Err(FrameError::InvalidJson(_))
        ));
    }

    #[test]
    fn envelope_round_trip_and_schema_rejection() {
        let sid = SessionId::new();
        let data = DataPayload::from_bytes("application/octet-stream", b"hello-dact").unwrap();
        let env =
            Envelope::from_payload(MessageType::Data, 1_700_000_000_000, Some(sid), None, &data)
                .unwrap();
        let wire = encode_envelope_frame(&env).unwrap();
        let decoded = decode_envelope_frame(&wire).unwrap();
        assert_eq!(decoded, env);
        let recovered: DataPayload = decoded.parse_payload().unwrap();
        assert_eq!(recovered.decode_bytes().unwrap(), b"hello-dact");

        // Reject top-level non-object JSON
        assert!(parse_envelope_body(b"[1,2,3]").is_err());

        // Reject unknown fields
        let unknown_field = serde_json::json!({
            "protocol_version": "0.5",
            "message_id": Uuid::new_v4(),
            "message_type": "PING",
            "sent_at_unix_ms": 10,
            "session_id": null,
            "extra_forbidden": true,
            "payload": {}
        });
        assert!(parse_envelope_body(unknown_field.to_string().as_bytes()).is_err());

        // Reject unknown message_type
        let bad_type = serde_json::json!({
            "protocol_version": "0.5",
            "message_id": Uuid::new_v4(),
            "message_type": "ARBITRARY_EXEC",
            "sent_at_unix_ms": 10,
            "session_id": null,
            "payload": {}
        });
        assert!(parse_envelope_body(bad_type.to_string().as_bytes()).is_err());

        // Reject payload > 128 properties
        let mut big_map = Map::new();
        for i in 0..=MAX_PAYLOAD_PROPERTIES {
            big_map.insert(format!("k{i}"), Value::Bool(true));
        }
        let big_env = Envelope::new(MessageType::Ping, 1, None, None, big_map);
        assert!(big_env.validate().is_err());
    }
}
