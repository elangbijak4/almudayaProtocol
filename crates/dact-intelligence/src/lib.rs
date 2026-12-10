//! Provider-neutral advisory intelligence contracts.
//!
//! Intelligence proposes; the Harness runtime validates, authorizes, and executes.
//! Core protocol and data-plane crates must not depend on this crate.

use dact_core::{DactError, HarnessId, SessionId, TopologyId};
use dact_topology_model::TopologyManifest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Observed or operator-declared metric for a candidate overlay link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredLinkMetric {
    pub from: HarnessId,
    pub to: HarnessId,
    pub latency_ms: u32,
    pub cost: u32,
}

/// Snapshot passed to the planner to synthesize a topology proposal.
#[derive(Debug, Clone)]
pub struct PlanningContext {
    pub session_id: SessionId,
    pub next_epoch: u64,
    pub membership_version: u64,
    pub members: BTreeSet<HarnessId>,
    pub metrics: Vec<DeclaredLinkMetric>,
    pub forbidden_edges: BTreeSet<(HarnessId, HarnessId)>,
}

/// Advisory proposal plus explainable rationale produced by an intelligence backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyPlanAdvice {
    pub topology_id: TopologyId,
    pub manifest: TopologyManifest,
    pub rationale: String,
    pub score: u64,
}

/// Deterministic or advisory topology planner contract.
pub trait IntelligencePlanner: Send + Sync {
    fn plan_topology(&self, ctx: &PlanningContext) -> Result<TopologyPlanAdvice, DactError>;
}

/// Optional model-backed advisory interface (disabled by default in PoC; never on data path).
pub trait OptionalModelAdvisor: Send + Sync {
    fn is_enabled(&self) -> bool {
        false
    }

    fn advise(&self, _ctx: &PlanningContext) -> Result<Option<String>, DactError> {
        Ok(None)
    }
}
