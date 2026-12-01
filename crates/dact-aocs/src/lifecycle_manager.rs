//! Manage capability states: discovered, staged, validated, approved, active,
//! suspended, and revoked.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityState {
    Discovered,
    Staged,
    Validated,
    Approved,
    Active,
    Suspended,
    Revoked,
}
