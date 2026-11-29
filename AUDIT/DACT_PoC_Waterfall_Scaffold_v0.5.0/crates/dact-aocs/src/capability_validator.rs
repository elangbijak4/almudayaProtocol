//! Validate manifest schema, provenance, integrity, compatibility and policy evidence.
#[derive(Debug, Clone)]
pub struct ValidationReport {
    pub accepted: bool,
    pub findings: Vec<String>,
}
