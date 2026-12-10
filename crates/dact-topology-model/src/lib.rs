//! DACT logical overlay topology model, canonical SHA-256 manifest hashing,
//! and graph/epoch invariant validation (no physical router or firewall mutation).

use dact_core::{DactError, HarnessId, SessionId, TopologyId};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use uuid::Uuid;

pub const TOPOLOGY_SCHEMA_VERSION: &str = "0.6";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TopologyMember {
    pub harness_id: Uuid,
    pub role: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TopologyEdge {
    pub from: Uuid,
    pub to: Uuid,
    pub transport_profile: String,
}

/// Overlay topology manifest matching `schemas/protocol/topology-manifest-v0.6.schema.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopologyManifest {
    pub topology_id: Uuid,
    pub schema_version: String,
    pub epoch: u64,
    pub session_id: Uuid,
    pub membership_version: u64,
    pub members: Vec<TopologyMember>,
    pub edges: Vec<TopologyEdge>,
    #[serde(default)]
    pub policy_refs: Vec<String>,
    #[serde(default)]
    pub provenance: serde_json::Map<String, serde_json::Value>,
    pub manifest_hash: String,
}

impl TopologyManifest {
    /// Create a canonical manifest and compute its deterministic SHA-256 `manifest_hash`.
    #[allow(clippy::too_many_arguments)]
    pub fn build_canonical(
        topology_id: TopologyId,
        epoch: u64,
        session_id: SessionId,
        membership_version: u64,
        mut members: Vec<TopologyMember>,
        mut edges: Vec<TopologyEdge>,
        mut policy_refs: Vec<String>,
        provenance: serde_json::Map<String, serde_json::Value>,
    ) -> Self {
        members.sort_by_key(|m| m.harness_id);
        edges.sort();
        policy_refs.sort();
        let mut manifest = Self {
            topology_id: topology_id.0,
            schema_version: TOPOLOGY_SCHEMA_VERSION.to_owned(),
            epoch,
            session_id: session_id.0,
            membership_version,
            members,
            edges,
            policy_refs,
            provenance,
            manifest_hash: String::new(),
        };
        manifest.manifest_hash = manifest.compute_canonical_hash();
        manifest
    }

    /// Deterministically hash the manifest fields excluding `manifest_hash`.
    pub fn compute_canonical_hash(&self) -> String {
        let mut sorted_members = self.members.clone();
        sorted_members.sort_by_key(|m| m.harness_id);
        let mut sorted_edges = self.edges.clone();
        sorted_edges.sort();
        let mut sorted_policies = self.policy_refs.clone();
        sorted_policies.sort();

        #[derive(Serialize)]
        struct CanonicalBody<'a> {
            topology_id: Uuid,
            schema_version: &'a str,
            epoch: u64,
            session_id: Uuid,
            membership_version: u64,
            members: Vec<TopologyMember>,
            edges: Vec<TopologyEdge>,
            policy_refs: Vec<String>,
        }

        let body = CanonicalBody {
            topology_id: self.topology_id,
            schema_version: &self.schema_version,
            epoch: self.epoch,
            session_id: self.session_id,
            membership_version: self.membership_version,
            members: sorted_members,
            edges: sorted_edges,
            policy_refs: sorted_policies,
        };
        let bytes = serde_json::to_vec(&body).unwrap_or_default();
        let digest = Sha256::digest(&bytes);
        digest.iter().map(|b| format!("{b:02x}")).collect()
    }

    pub fn member_ids(&self) -> BTreeSet<HarnessId> {
        self.members
            .iter()
            .map(|m| HarnessId(m.harness_id))
            .collect()
    }

    /// Validate structural invariants, canonical hash integrity, and expected session/epoch binding.
    pub fn validate(
        &self,
        expected_session: Option<SessionId>,
        expected_epoch: Option<u64>,
    ) -> Result<(), DactError> {
        if self.schema_version != TOPOLOGY_SCHEMA_VERSION {
            return Err(DactError::Validation(format!(
                "unsupported topology schema_version {}",
                self.schema_version
            )));
        }
        if let Some(sid) = expected_session {
            if self.session_id != sid.0 {
                return Err(DactError::Validation("topology session_id mismatch".into()));
            }
        }
        if let Some(ep) = expected_epoch {
            if self.epoch != ep {
                return Err(DactError::StaleEpoch(format!(
                    "expected epoch {ep}, got {}",
                    self.epoch
                )));
            }
        }
        if self.members.is_empty() {
            return Err(DactError::Validation(
                "topology must contain at least one member".into(),
            ));
        }

        let mut member_set = BTreeSet::new();
        for m in &self.members {
            if m.role.trim().is_empty() {
                return Err(DactError::Validation("member role cannot be empty".into()));
            }
            if !member_set.insert(m.harness_id) {
                return Err(DactError::Validation(format!(
                    "duplicate topology member {}",
                    m.harness_id
                )));
            }
        }

        let mut seen_edges = BTreeSet::new();
        for edge in &self.edges {
            if edge.from == edge.to {
                return Err(DactError::Validation("self-edge forbidden".into()));
            }
            if !member_set.contains(&edge.from) || !member_set.contains(&edge.to) {
                return Err(DactError::Validation(
                    "edge endpoint missing from member set".into(),
                ));
            }
            if edge.transport_profile != "tcp-tls" && edge.transport_profile != "dact/0.5" {
                return Err(DactError::Validation(format!(
                    "unsupported edge transport_profile {}",
                    edge.transport_profile
                )));
            }
            if !seen_edges.insert((edge.from, edge.to)) {
                return Err(DactError::Validation(format!(
                    "duplicate edge {} -> {}",
                    edge.from, edge.to
                )));
            }
        }

        let expected_hash = self.compute_canonical_hash();
        if self.manifest_hash != expected_hash {
            return Err(DactError::Validation(
                "manifest_hash verification failed".into(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_manifest_validates_and_rejects_tampering_or_self_edges() {
        let a = HarnessId::new();
        let b = HarnessId::new();
        let sid = SessionId::new();
        let valid = TopologyManifest::build_canonical(
            TopologyId::new(),
            1,
            sid,
            1,
            vec![
                TopologyMember {
                    harness_id: b.0,
                    role: "peer".into(),
                },
                TopologyMember {
                    harness_id: a.0,
                    role: "coordinator".into(),
                },
            ],
            vec![TopologyEdge {
                from: a.0,
                to: b.0,
                transport_profile: "tcp-tls".into(),
            }],
            vec!["policy/default".into()],
            serde_json::Map::new(),
        );
        assert!(valid.validate(Some(sid), Some(1)).is_ok());

        // Self-edge rejected
        let self_edge = TopologyManifest::build_canonical(
            TopologyId::new(),
            1,
            sid,
            1,
            vec![TopologyMember {
                harness_id: a.0,
                role: "peer".into(),
            }],
            vec![TopologyEdge {
                from: a.0,
                to: a.0,
                transport_profile: "tcp-tls".into(),
            }],
            vec![],
            serde_json::Map::new(),
        );
        assert!(self_edge.validate(Some(sid), Some(1)).is_err());

        // Hash tampering rejected
        let mut tampered = valid.clone();
        tampered.epoch = 2;
        assert!(tampered.validate(Some(sid), Some(2)).is_err());
    }
}
