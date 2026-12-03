//! Overlay-only staged topology activation, rollback, and local emergency execution.
//!
//! Lifecycle: `PREPARE -> VALIDATE -> STAGE -> ACTIVATE -> VERIFY -> COMMIT -> RETIRE_OLD`
//! Failure:   `ABORT -> ROLLBACK -> VERIFY_ROLLBACK`
//! Does not mutate OS routing tables, host firewalls, switches, or physical interfaces.

use dact_core::{DactError, HarnessId};
use dact_policy::{LocalActionKind, PolicyEngine};
use dact_topology_model::TopologyManifest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MorphStage {
    Idle,
    Prepare,
    Validate,
    Stage,
    Activate,
    Verify,
    Commit,
    RetireOld,
    Abort,
    Rollback,
    VerifyRollback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RuntimeHealth {
    Healthy,
    UnhealthyRollbackFailed,
}

/// Overlay topology activation runtime.
#[derive(Debug, Clone)]
pub struct TopologyRuntime {
    active_topology: Option<TopologyManifest>,
    active_epoch: u64,
    baseline_contract_hash: String,
    stage: MorphStage,
    health: RuntimeHealth,
    last_stage_trace: Vec<MorphStage>,
    local_prioritized_queues: BTreeSet<String>,
    quarantined_peers: BTreeSet<HarnessId>,
}

impl TopologyRuntime {
    pub fn new(baseline_contract_hash: impl Into<String>) -> Self {
        Self {
            active_topology: None,
            active_epoch: 0,
            baseline_contract_hash: baseline_contract_hash.into(),
            stage: MorphStage::Idle,
            health: RuntimeHealth::Healthy,
            last_stage_trace: Vec::new(),
            local_prioritized_queues: BTreeSet::new(),
            quarantined_peers: BTreeSet::new(),
        }
    }

    pub fn active_topology(&self) -> Option<&TopologyManifest> {
        self.active_topology.as_ref()
    }

    pub fn active_epoch(&self) -> u64 {
        self.active_epoch
    }

    pub fn baseline_contract_hash(&self) -> &str {
        &self.baseline_contract_hash
    }

    pub fn health(&self) -> RuntimeHealth {
        self.health
    }

    pub fn last_stage_trace(&self) -> &[MorphStage] {
        &self.last_stage_trace
    }

    pub fn quarantined_peers(&self) -> &BTreeSet<HarnessId> {
        &self.quarantined_peers
    }

    /// Execute staged overlay morphing with atomic rollback on verification failure.
    pub fn apply_committed_topology<F>(
        &mut self,
        candidate: TopologyManifest,
        policy: &PolicyEngine,
        verify_activation: F,
    ) -> Result<(), DactError>
    where
        F: FnOnce(&TopologyManifest) -> Result<(), DactError>,
    {
        if self.health != RuntimeHealth::Healthy {
            return Err(DactError::Runtime(
                "topology mutation blocked: runtime unhealthy".into(),
            ));
        }

        let mut trace = vec![MorphStage::Prepare];
        self.stage = MorphStage::Validate;
        trace.push(MorphStage::Validate);

        let expected_epoch = self.active_epoch + 1;
        if let Err(err) = candidate.validate(None, Some(expected_epoch)) {
            self.stage = MorphStage::Abort;
            trace.push(MorphStage::Abort);
            self.last_stage_trace = trace;
            return Err(err);
        }

        for edge in &candidate.edges {
            if let Err(err) = policy.authorize_topology_edge(
                HarnessId(edge.from),
                HarnessId(edge.to),
                &edge.transport_profile,
            ) {
                self.stage = MorphStage::Abort;
                trace.push(MorphStage::Abort);
                self.last_stage_trace = trace;
                return Err(err);
            }
        }

        let previous_topology = self.active_topology.clone();
        self.stage = MorphStage::Stage;
        trace.push(MorphStage::Stage);

        self.stage = MorphStage::Activate;
        trace.push(MorphStage::Activate);
        self.active_topology = Some(candidate.clone());

        self.stage = MorphStage::Verify;
        trace.push(MorphStage::Verify);

        if let Err(err) = verify_activation(&candidate) {
            self.stage = MorphStage::Abort;
            trace.push(MorphStage::Abort);
            self.stage = MorphStage::Rollback;
            trace.push(MorphStage::Rollback);
            self.active_topology = previous_topology;
            self.stage = MorphStage::VerifyRollback;
            trace.push(MorphStage::VerifyRollback);
            if let Some(prev) = &self.active_topology {
                if prev.validate(None, Some(self.active_epoch)).is_err() {
                    self.health = RuntimeHealth::UnhealthyRollbackFailed;
                    self.last_stage_trace = trace;
                    return Err(DactError::Runtime(
                        "rollback verification failed; runtime marked unhealthy".into(),
                    ));
                }
            }
            self.stage = MorphStage::Idle;
            self.last_stage_trace = trace;
            return Err(err);
        }

        self.active_epoch = candidate.epoch;
        self.stage = MorphStage::Commit;
        trace.push(MorphStage::Commit);
        self.stage = MorphStage::RetireOld;
        trace.push(MorphStage::RetireOld);
        self.stage = MorphStage::Idle;
        self.last_stage_trace = trace;
        Ok(())
    }

    /// Execute an authorized Emergency Local Action without modifying shared epoch or contract hash.
    pub fn apply_local_action(
        &mut self,
        kind: LocalActionKind,
        target: &str,
        policy: &PolicyEngine,
    ) -> Result<(), DactError> {
        policy.authorize_local_action(&kind)?;
        match kind {
            LocalActionKind::PrioritizeTransferQueue => {
                self.local_prioritized_queues.insert(target.to_owned());
            }
            LocalActionKind::SelectAlternateAuthorizedRoute => {
                if target.trim().is_empty() {
                    return Err(DactError::Validation("route target required".into()));
                }
            }
            LocalActionKind::QuarantinePeerConnection => {
                let id = uuid::Uuid::parse_str(target)
                    .map(HarnessId)
                    .map_err(|_| DactError::Validation("valid Harness UUID required".into()))?;
                self.quarantined_peers.insert(id);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dact_core::{SessionId, TopologyId};
    use dact_policy::PeerPermissions;
    use dact_topology_model::{TopologyEdge, TopologyMember};

    fn test_manifest(sid: SessionId, epoch: u64, a: HarnessId, b: HarnessId) -> TopologyManifest {
        TopologyManifest::build_canonical(
            TopologyId::new(),
            epoch,
            sid,
            1,
            vec![
                TopologyMember {
                    harness_id: a.0,
                    role: "peer".into(),
                },
                TopologyMember {
                    harness_id: b.0,
                    role: "peer".into(),
                },
            ],
            vec![TopologyEdge {
                from: a.0,
                to: b.0,
                transport_profile: "tcp-tls".into(),
            }],
            vec![],
            serde_json::Map::new(),
        )
    }

    #[test]
    fn staged_morph_commits_or_rolls_back_preserving_epoch_and_local_invariants() {
        let a = HarnessId::new();
        let b = HarnessId::new();
        let sid = SessionId::new();
        let mut policy = PolicyEngine::new();
        policy.allow_peer(a, PeerPermissions::full_participant());
        policy.allow_peer(b, PeerPermissions::full_participant());
        policy.preauthorize_local_action(LocalActionKind::PrioritizeTransferQueue);

        let mut rt = TopologyRuntime::new("contract-abc");
        let m1 = test_manifest(sid, 1, a, b);
        rt.apply_committed_topology(m1.clone(), &policy, |_| Ok(()))
            .unwrap();
        assert_eq!(rt.active_epoch(), 1);
        assert!(rt.last_stage_trace().contains(&MorphStage::RetireOld));

        // Failing verification rolls back cleanly to epoch 1
        let m2 = test_manifest(sid, 2, a, b);
        let res = rt.apply_committed_topology(m2, &policy, |_| {
            Err(DactError::Runtime("simulated verification failure".into()))
        });
        assert!(res.is_err());
        assert_eq!(rt.active_epoch(), 1);
        assert_eq!(
            rt.active_topology().unwrap().manifest_hash,
            m1.manifest_hash
        );
        assert!(rt.last_stage_trace().contains(&MorphStage::VerifyRollback));

        // Emergency Local Action leaves epoch and contract hash untouched
        rt.apply_local_action(
            LocalActionKind::PrioritizeTransferQueue,
            "session-q1",
            &policy,
        )
        .unwrap();
        assert_eq!(rt.active_epoch(), 1);
        assert_eq!(rt.baseline_contract_hash(), "contract-abc");
    }
}
