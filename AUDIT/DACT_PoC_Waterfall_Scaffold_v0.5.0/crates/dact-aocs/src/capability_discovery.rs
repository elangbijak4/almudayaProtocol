//! Discovery of capability metadata from local sources and authenticated peers.
//! A discovered pack is an untrusted candidate, never an automatically trusted capability.
#[derive(Debug, Clone)]
pub struct CapabilityCandidate {
    pub publisher_id: String,
    pub capability_id: String,
    pub version: String,
    pub source: String,
}
