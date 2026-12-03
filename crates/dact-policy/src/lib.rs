//! Default-deny authorization policy engine for DACT Harness operations.
//!
//! Authentication does not itself grant permissions; every protected operation
//! (connect, DATA transfer, topology propose/vote, emergency action, and overlay edge)
//! must be explicitly permitted by local policy.

use dact_core::{DactError, HarnessId};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Explicit permission set assigned to an authenticated peer by local operator policy.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PeerPermissions {
    pub can_connect: bool,
    pub can_send_data: bool,
    pub can_propose_topology: bool,
    pub can_vote_topology: bool,
    pub can_emergency_shared: bool,
}

impl PeerPermissions {
    /// Standard full-participant permission set inside an operator-authorized PoC session.
    pub fn full_participant() -> Self {
        Self {
            can_connect: true,
            can_send_data: true,
            can_propose_topology: true,
            can_vote_topology: true,
            can_emergency_shared: true,
        }
    }
}

/// Authorized pre-approved local emergency action kinds (ADR-029).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LocalActionKind {
    SelectAlternateAuthorizedRoute,
    PrioritizeTransferQueue,
    QuarantinePeerConnection,
}

/// Policy-controlled operations checked at runtime boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyOperation {
    Connect,
    SendData,
    ProposeTopology,
    VoteTopology,
    EmergencySharedPropose,
}

/// Deterministic, fail-closed, default-deny policy engine.
#[derive(Debug, Clone)]
pub struct PolicyEngine {
    default_deny: bool,
    peer_permissions: BTreeMap<HarnessId, PeerPermissions>,
    revoked_peers: BTreeSet<HarnessId>,
    allowed_local_actions: BTreeSet<LocalActionKind>,
    allowed_transport_profiles: BTreeSet<String>,
    forbidden_edges: BTreeSet<(HarnessId, HarnessId)>,
}

impl Default for PolicyEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PolicyEngine {
    /// Construct a fail-closed default-deny policy engine.
    pub fn new() -> Self {
        let mut allowed_transport_profiles = BTreeSet::new();
        allowed_transport_profiles.insert("tcp-tls".to_owned());
        allowed_transport_profiles.insert("dact/0.5".to_owned());
        Self {
            default_deny: true,
            peer_permissions: BTreeMap::new(),
            revoked_peers: BTreeSet::new(),
            allowed_local_actions: BTreeSet::new(),
            allowed_transport_profiles,
            forbidden_edges: BTreeSet::new(),
        }
    }

    pub fn allow_peer(&mut self, peer: HarnessId, permissions: PeerPermissions) {
        self.peer_permissions.insert(peer, permissions);
    }

    pub fn revoke_peer(&mut self, peer: HarnessId) {
        self.revoked_peers.insert(peer);
    }

    pub fn is_revoked(&self, peer: HarnessId) -> bool {
        self.revoked_peers.contains(&peer)
    }

    pub fn preauthorize_local_action(&mut self, action: LocalActionKind) {
        self.allowed_local_actions.insert(action);
    }

    pub fn forbid_edge(&mut self, from: HarnessId, to: HarnessId) {
        self.forbidden_edges.insert((from, to));
    }

    /// Check whether a peer is authorized for a given protocol operation.
    pub fn authorize_peer(
        &self,
        peer: HarnessId,
        operation: PolicyOperation,
    ) -> Result<(), DactError> {
        if self.revoked_peers.contains(&peer) {
            return Err(DactError::Unauthorized("peer is revoked".into()));
        }
        let Some(perms) = self.peer_permissions.get(&peer) else {
            if self.default_deny {
                return Err(DactError::Unauthorized(
                    "default deny: peer not allowlisted".into(),
                ));
            }
            return Ok(());
        };
        let allowed = match operation {
            PolicyOperation::Connect => perms.can_connect,
            PolicyOperation::SendData => perms.can_send_data,
            PolicyOperation::ProposeTopology => perms.can_propose_topology,
            PolicyOperation::VoteTopology => perms.can_vote_topology,
            PolicyOperation::EmergencySharedPropose => perms.can_emergency_shared,
        };
        if !allowed {
            return Err(DactError::Unauthorized(format!(
                "peer {peer} denied for {operation:?}"
            )));
        }
        Ok(())
    }

    /// Check whether a pre-authorized Emergency Local Action may run without consensus.
    pub fn authorize_local_action(&self, action: &LocalActionKind) -> Result<(), DactError> {
        if !self.allowed_local_actions.contains(action) {
            return Err(DactError::Unauthorized(format!(
                "local emergency action {action:?} is not pre-authorized"
            )));
        }
        Ok(())
    }

    /// Validate an overlay topology edge against local security/policy constraints.
    pub fn authorize_topology_edge(
        &self,
        from: HarnessId,
        to: HarnessId,
        transport_profile: &str,
    ) -> Result<(), DactError> {
        if self.revoked_peers.contains(&from) || self.revoked_peers.contains(&to) {
            return Err(DactError::Unauthorized(
                "edge references a revoked peer".into(),
            ));
        }
        if !self.allowed_transport_profiles.contains(transport_profile) {
            return Err(DactError::Validation(format!(
                "disallowed transport profile {transport_profile}"
            )));
        }
        if self.forbidden_edges.contains(&(from, to)) {
            return Err(DactError::Unauthorized(format!(
                "topology edge {from} -> {to} forbidden by policy"
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_deny_blocks_unknown_and_revoked_peers() {
        let mut policy = PolicyEngine::new();
        let peer_a = HarnessId::new();
        let peer_b = HarnessId::new();
        assert!(policy
            .authorize_peer(peer_a, PolicyOperation::Connect)
            .is_err());

        policy.allow_peer(
            peer_a,
            PeerPermissions {
                can_connect: true,
                can_send_data: true,
                can_propose_topology: false,
                can_vote_topology: true,
                can_emergency_shared: false,
            },
        );
        assert!(policy
            .authorize_peer(peer_a, PolicyOperation::Connect)
            .is_ok());
        assert!(policy
            .authorize_peer(peer_a, PolicyOperation::ProposeTopology)
            .is_err());

        policy.revoke_peer(peer_a);
        assert!(policy
            .authorize_peer(peer_a, PolicyOperation::Connect)
            .is_err());
        assert!(policy
            .authorize_topology_edge(peer_a, peer_b, "tcp-tls")
            .is_err());
    }

    #[test]
    fn local_action_requires_preauthorization() {
        let mut policy = PolicyEngine::new();
        assert!(policy
            .authorize_local_action(&LocalActionKind::PrioritizeTransferQueue)
            .is_err());
        policy.preauthorize_local_action(LocalActionKind::PrioritizeTransferQueue);
        assert!(policy
            .authorize_local_action(&LocalActionKind::PrioritizeTransferQueue)
            .is_ok());
    }
}
