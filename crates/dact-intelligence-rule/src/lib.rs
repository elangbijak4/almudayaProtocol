//! Deterministic, zero-LLM rule planner for DACT PoC topology synthesis.

use dact_core::{DactError, TopologyId};
use dact_intelligence::{IntelligencePlanner, PlanningContext, TopologyPlanAdvice};
use dact_topology_model::{TopologyEdge, TopologyManifest, TopologyMember};
use std::collections::BTreeMap;

/// Deterministic local planner using declared link metrics + stable UUID tie-breaking.
#[derive(Debug, Default, Clone)]
pub struct DeterministicTopologyPlanner;

impl DeterministicTopologyPlanner {
    pub fn new() -> Self {
        Self
    }
}

impl IntelligencePlanner for DeterministicTopologyPlanner {
    fn plan_topology(&self, ctx: &PlanningContext) -> Result<TopologyPlanAdvice, DactError> {
        if ctx.members.is_empty() {
            return Err(DactError::Validation(
                "cannot plan topology for zero members".into(),
            ));
        }

        let sorted_ids: Vec<_> = ctx.members.iter().copied().collect();
        let coordinator = sorted_ids[0];
        let members: Vec<TopologyMember> = sorted_ids
            .iter()
            .map(|id| TopologyMember {
                harness_id: id.0,
                role: if *id == coordinator {
                    "coordinator".to_owned()
                } else {
                    "peer".to_owned()
                },
            })
            .collect();

        let metric_map: BTreeMap<_, _> = ctx
            .metrics
            .iter()
            .map(|m| ((m.from, m.to), (m.latency_ms, m.cost)))
            .collect();

        let mut edges = Vec::new();
        let mut total_score = 0u64;
        for (idx, from) in sorted_ids.iter().enumerate() {
            if sorted_ids.len() == 1 {
                break;
            }
            let next = sorted_ids[(idx + 1) % sorted_ids.len()];
            if !ctx.forbidden_edges.contains(&(*from, next)) {
                let (lat, cost) = metric_map.get(&(*from, next)).copied().unwrap_or((10, 1));
                total_score += u64::from(lat) + u64::from(cost);
                edges.push(TopologyEdge {
                    from: from.0,
                    to: next.0,
                    transport_profile: "tcp-tls".to_owned(),
                });
            }
        }

        // Deterministic stable TopologyId derived from session + epoch inputs would also work;
        // here we use UUID v5-style or fresh v4 while canonical hash covers topology structure.
        let mut provenance = serde_json::Map::new();
        provenance.insert(
            "planner".into(),
            serde_json::Value::String("deterministic-rule-v1".into()),
        );
        provenance.insert("llm_used".into(), serde_json::Value::Bool(false));

        let tid = TopologyId::new();
        let manifest = TopologyManifest::build_canonical(
            tid,
            ctx.next_epoch,
            ctx.session_id,
            ctx.membership_version,
            members,
            edges,
            vec!["policy/default".to_owned()],
            provenance,
        );

        Ok(TopologyPlanAdvice {
            topology_id: tid,
            manifest,
            rationale: format!(
                "deterministic ring/overlay across {} members for epoch {} without LLM (score={total_score})",
                sorted_ids.len(),
                ctx.next_epoch
            ),
            score: total_score,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dact_core::{HarnessId, SessionId};
    use std::collections::BTreeSet;
    use uuid::Uuid;

    #[test]
    fn planner_is_deterministic_and_requires_no_llm() {
        let mut members = BTreeSet::new();
        members.insert(HarnessId(Uuid::from_u128(1)));
        members.insert(HarnessId(Uuid::from_u128(2)));
        members.insert(HarnessId(Uuid::from_u128(3)));

        let ctx = PlanningContext {
            session_id: SessionId::new(),
            next_epoch: 1,
            membership_version: 1,
            members,
            metrics: vec![],
            forbidden_edges: BTreeSet::new(),
        };

        let planner = DeterministicTopologyPlanner::new();
        let a = planner.plan_topology(&ctx).unwrap();
        let b = planner.plan_topology(&ctx).unwrap();
        assert_eq!(a.manifest.edges, b.manifest.edges);
        assert_eq!(a.manifest.members, b.manifest.members);
        assert_eq!(a.score, b.score);
        assert!(a.rationale.contains("without LLM"));
    }
}
