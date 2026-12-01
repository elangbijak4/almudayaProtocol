//! DACT v0.5.1 bounded frame parsing primitives.
//!
//! This module implements framing and strict JSON syntax checks only. It does
//! not implement networking, envelope authorization, or TLS.

use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::collections::HashSet;
use std::fmt;

pub const MAX_FRAME_BODY_BYTES: usize = 1_048_576;
pub const MAX_JSON_DEPTH: usize = 32;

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

        let mut values = serde_json::Map::new();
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
    if value.len() % 2 != 0 {
        return None;
    }
    value
        .as_bytes()
        .chunks_exact(2)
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

fn parse_json_strict(body: &[u8]) -> Result<Value, FrameError> {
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

/// Decode exactly one uint32-big-endian-length-prefixed JSON body.
pub fn decode_frame(frame: &[u8]) -> Result<Value, FrameError> {
    if frame.len() < 4 {
        return Err(FrameError::MissingPrefix);
    }

    let declared = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]) as usize;
    if declared == 0 {
        return Err(FrameError::ZeroLength);
    }
    if declared > MAX_FRAME_BODY_BYTES {
        return Err(FrameError::Oversized {
            declared,
            maximum: MAX_FRAME_BODY_BYTES,
        });
    }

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
        // Insert padding inside the string value without changing JSON validity.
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
}
