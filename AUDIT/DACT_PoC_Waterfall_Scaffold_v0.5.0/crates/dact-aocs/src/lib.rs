//! DACT Agent Operational & Capability System (AOCS).
//!
//! Scaffold only: interfaces and module boundaries are intentionally minimal.
//! No dynamic code execution, remote pack installation, or privileged network
//! mutation is implemented in this crate.

pub mod capability_registry;
pub mod capability_discovery;
pub mod instruction_loader;
pub mod dependency_resolver;
pub mod workflow_orchestrator;
pub mod capability_validator;
pub mod lifecycle_manager;

pub const AOCS_SCHEMA_VERSION: &str = "0.1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapabilityTrust {
    LocalDevelopment,
    VerifiedPublisher,
    Allowlisted,
    Untrusted,
    Revoked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationStatus {
    NotValidated,
    Valid,
    Rejected,
    Revoked,
}
