//! Generic feature-bound service runtime; no hard-coded service catalogue.
//!
//! v0.5.0 adds architectural boundaries for feature-provided adapter bindings and
//! shared lifecycle governance. This crate remains a scaffold, not a functioning runtime.
//! No adapter loading, signature verification, sandboxing, dispatch or isolation is implemented.

pub mod adapter_lifecycle;
pub mod adapter_registry;
pub mod adapter_supervisor;
pub mod dispatch;

/// Explicit scaffold status; not evidence of functional implementation.
pub const SCAFFOLD_STATUS: &str = "architecture_scaffold_not_implemented";
