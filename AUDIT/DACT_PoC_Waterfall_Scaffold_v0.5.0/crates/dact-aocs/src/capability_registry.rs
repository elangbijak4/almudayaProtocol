//! Local capability manifest index. Persistence and signature verification are TODO.
#[derive(Debug, Clone)]
pub struct CapabilityRecord {
    pub capability_id: String,
    pub version: String,
    pub manifest_digest: String,
    pub validation_status: String,
}
