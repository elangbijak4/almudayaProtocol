//! One-Handshake Multi-Consensus coordinator profile for DACT PoC (ADR-028, ADR-029, ADR-030).
//!
//! Deliberate PoC simplification: deterministic coordinator selected as the lexicographically
//! smallest eligible Harness UUID in the active membership. Crash/omission fault model only;
//! no Byzantine fault tolerance (BFT) is claimed.

use dact_core::{DactError, HarnessId, ProposalId, SessionId};
use dact_topology_model::TopologyManifest;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Strict majority quorum formula: `floor(N / 2) + 1`.
pub fn strict_majority(eligible_count: usize) -> usize {
    eligible_count / 2 + 1
}

/// Deterministic PoC coordinator selection: lexicographically smallest hyphenated UUID.
pub fn select_coordinator(members: &BTreeSet<HarnessId>) -> Option<HarnessId> {
    members.iter().min_by_key(|id| id.to_canonical()).copied()
}

/// Frozen eligible membership snapshot captured at proposal creation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MembershipSnapshot {
    pub membership_version: u64,
    pub members: BTreeSet<HarnessId>,
}

impl MembershipSnapshot {
    pub fn new(membership_version: u64, members: BTreeSet<HarnessId>) -> Result<Self, DactError> {
        if members.is_empty() {
            return Err(DactError::Validation(
                "membership snapshot cannot be empty".into(),
            ));
        }
        Ok(Self {
            membership_version,
            members,
        })
    }

    pub fn quorum_required(&self) -> usize {
        strict_majority(self.members.len())
    }

    pub fn contains(&self, peer: HarnessId) -> bool {
        self.members.contains(&peer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProposalUrgency {
    Normal,
    EmergencyShared,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProposalState {
    Proposed,
    Committed,
    Aborted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VoteDecision {
    Approve,
    Reject,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyProposal {
    pub proposal_id: ProposalId,
    pub session_id: SessionId,
    pub base_epoch: u64,
    pub target_epoch: u64,
    pub snapshot: MembershipSnapshot,
    pub candidate: TopologyManifest,
    pub urgency: ProposalUrgency,
    pub created_at_ms: u64,
    pub deadline_ms: u64,
    pub counter_deadline_ms: u64,
    pub proposer_id: HarnessId,
    pub state: ProposalState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyVote {
    pub proposal_id: ProposalId,
    pub voter_id: HarnessId,
    pub manifest_hash: String,
    pub decision: VoteDecision,
    pub sent_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterProposal {
    pub counter_id: ProposalId,
    pub parent_proposal_id: ProposalId,
    pub base_epoch: u64,
    pub proposer_id: HarnessId,
    pub candidate: TopologyManifest,
    pub submitted_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopologyCommit {
    pub proposal_id: ProposalId,
    pub previous_epoch: u64,
    pub new_epoch: u64,
    pub manifest_hash: String,
    pub approval_set: BTreeSet<HarnessId>,
    pub quorum_required: usize,
    pub committed_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdoptionState {
    Adopted,
    ResyncRequired,
    Excluded,
}

#[derive(Debug, Clone)]
struct ActiveRound {
    proposal: TopologyProposal,
    votes: BTreeMap<HarnessId, TopologyVote>,
    counter_proposals: Vec<CounterProposal>,
}

/// Deterministic single-proposal consensus state machine bound to one session/membership.
#[derive(Debug, Clone)]
pub struct ConsensusEngine {
    session_id: SessionId,
    active_epoch: u64,
    membership_version: u64,
    active_members: BTreeSet<HarnessId>,
    coordinator_id: HarnessId,
    active_round: Option<ActiveRound>,
    adoption_status: BTreeMap<HarnessId, AdoptionState>,
    history: Vec<TopologyCommit>,
}

impl ConsensusEngine {
    pub fn new(
        session_id: SessionId,
        initial_members: BTreeSet<HarnessId>,
    ) -> Result<Self, DactError> {
        let coordinator_id = select_coordinator(&initial_members).ok_or_else(|| {
            DactError::Validation("cannot elect coordinator from empty set".into())
        })?;
        Ok(Self {
            session_id,
            active_epoch: 0,
            membership_version: 1,
            active_members: initial_members,
            coordinator_id,
            active_round: None,
            adoption_status: BTreeMap::new(),
            history: Vec::new(),
        })
    }

    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    pub fn active_epoch(&self) -> u64 {
        self.active_epoch
    }

    pub fn coordinator_id(&self) -> HarnessId {
        self.coordinator_id
    }

    pub fn active_members(&self) -> &BTreeSet<HarnessId> {
        &self.active_members
    }

    pub fn adoption_status(&self) -> &BTreeMap<HarnessId, AdoptionState> {
        &self.adoption_status
    }

    pub fn has_active_proposal(&self) -> bool {
        self.active_round.is_some()
    }

    pub fn active_proposal(&self) -> Option<&TopologyProposal> {
        self.active_round.as_ref().map(|r| &r.proposal)
    }

    /// Add or update active membership for *subsequent* rounds (never mutates a frozen in-flight snapshot).
    pub fn set_active_members(&mut self, members: BTreeSet<HarnessId>) -> Result<(), DactError> {
        let coordinator_id = select_coordinator(&members)
            .ok_or_else(|| DactError::Validation("active members cannot be empty".into()))?;
        self.membership_version += 1;
        self.active_members = members;
        self.coordinator_id = coordinator_id;
        Ok(())
    }

    /// Open a serialized topology proposal round after checking coordinator identity, epoch, and manifest.
    #[allow(clippy::too_many_arguments)]
    pub fn open_proposal(
        &mut self,
        proposer_id: HarnessId,
        base_epoch: u64,
        candidate: TopologyManifest,
        urgency: ProposalUrgency,
        created_at_ms: u64,
        deadline_ms: u64,
        counter_deadline_ms: u64,
    ) -> Result<TopologyProposal, DactError> {
        if self.active_round.is_some() {
            return Err(DactError::ProposalInProgress(
                "coordinator allows one active proposal round at a time".into(),
            ));
        }
        if proposer_id != self.coordinator_id {
            return Err(DactError::Unauthorized(format!(
                "only session coordinator {} may open proposal, got {}",
                self.coordinator_id, proposer_id
            )));
        }
        if base_epoch != self.active_epoch {
            return Err(DactError::StaleEpoch(format!(
                "proposal base_epoch {base_epoch} != active_epoch {}",
                self.active_epoch
            )));
        }
        if deadline_ms <= created_at_ms || counter_deadline_ms > deadline_ms {
            return Err(DactError::Validation(
                "invalid proposal or counter-proposal deadline".into(),
            ));
        }

        let target_epoch = self.active_epoch + 1;
        candidate.validate(Some(self.session_id), Some(target_epoch))?;

        let snapshot =
            MembershipSnapshot::new(self.membership_version, self.active_members.clone())?;
        let proposal = TopologyProposal {
            proposal_id: ProposalId::new(),
            session_id: self.session_id,
            base_epoch,
            target_epoch,
            snapshot,
            candidate,
            urgency,
            created_at_ms,
            deadline_ms,
            counter_deadline_ms,
            proposer_id,
            state: ProposalState::Proposed,
        };

        self.active_round = Some(ActiveRound {
            proposal: proposal.clone(),
            votes: BTreeMap::new(),
            counter_proposals: Vec::new(),
        });
        Ok(proposal)
    }

    /// Record one authenticated peer vote against the frozen membership snapshot.
    pub fn record_vote(&mut self, vote: TopologyVote) -> Result<usize, DactError> {
        let round = self
            .active_round
            .as_mut()
            .ok_or_else(|| DactError::Validation("no active topology proposal".into()))?;
        if vote.proposal_id != round.proposal.proposal_id {
            return Err(DactError::Validation("vote proposal_id mismatch".into()));
        }
        if vote.manifest_hash != round.proposal.candidate.manifest_hash {
            return Err(DactError::Validation("vote manifest_hash mismatch".into()));
        }
        if vote.sent_at_ms > round.proposal.deadline_ms {
            return Err(DactError::Timeout(
                "vote received after proposal deadline".into(),
            ));
        }
        if !round.proposal.snapshot.contains(vote.voter_id) {
            return Err(DactError::Unauthorized(
                "voter is not in frozen eligible membership snapshot".into(),
            ));
        }
        if let Some(existing) = round.votes.get(&vote.voter_id) {
            if existing.decision == vote.decision && existing.manifest_hash == vote.manifest_hash {
                return Ok(self.current_approvals());
            }
            return Err(DactError::InvalidVote(
                "conflicting duplicate vote from same peer".into(),
            ));
        }
        round.votes.insert(vote.voter_id, vote);
        Ok(self.current_approvals())
    }

    /// Accept a time-bounded counter-proposal without resetting the active proposal deadline.
    pub fn submit_counter_proposal(&mut self, cp: CounterProposal) -> Result<(), DactError> {
        let round = self
            .active_round
            .as_mut()
            .ok_or_else(|| DactError::Validation("no active topology proposal".into()))?;
        if cp.parent_proposal_id != round.proposal.proposal_id {
            return Err(DactError::Validation(
                "counter-proposal parent_proposal_id mismatch".into(),
            ));
        }
        if cp.base_epoch != round.proposal.base_epoch {
            return Err(DactError::StaleEpoch(
                "counter-proposal base_epoch mismatch".into(),
            ));
        }
        if !round.proposal.snapshot.contains(cp.proposer_id) {
            return Err(DactError::Unauthorized(
                "counter-proposer not in frozen membership snapshot".into(),
            ));
        }
        if cp.submitted_at_ms > round.proposal.counter_deadline_ms {
            return Err(DactError::Timeout(
                "counter-proposal submitted after counter deadline".into(),
            ));
        }
        cp.candidate
            .validate(Some(self.session_id), Some(round.proposal.target_epoch))?;
        round.counter_proposals.push(cp);
        Ok(())
    }

    pub fn current_approvals(&self) -> usize {
        self.active_round
            .as_ref()
            .map(|r| {
                r.votes
                    .values()
                    .filter(|v| v.decision == VoteDecision::Approve)
                    .count()
            })
            .unwrap_or(0)
    }

    pub fn quorum_met(&self) -> bool {
        self.active_round
            .as_ref()
            .is_some_and(|r| self.current_approvals() >= r.proposal.snapshot.quorum_required())
    }

    /// Evaluate timeout: if deadline elapsed without quorum, abort and retain active epoch.
    pub fn abort_if_timed_out(&mut self, now_ms: u64) -> Option<ProposalId> {
        let timed_out = self
            .active_round
            .as_ref()
            .is_some_and(|r| now_ms >= r.proposal.deadline_ms && !self.quorum_met());
        if timed_out {
            let round = self.active_round.take()?;
            return Some(round.proposal.proposal_id);
        }
        None
    }

    /// Abort active round explicitly (for example after activation verification failure).
    pub fn abort_active_round(&mut self) -> Option<ProposalId> {
        self.active_round.take().map(|r| r.proposal.proposal_id)
    }

    /// Commit active proposal once strict-majority quorum and validation are satisfied.
    /// Does NOT wait for pending counter-proposals once quorum is reached.
    pub fn commit_if_quorum(&mut self, committed_at_ms: u64) -> Result<TopologyCommit, DactError> {
        let round = self
            .active_round
            .as_ref()
            .ok_or_else(|| DactError::Validation("no active proposal to commit".into()))?;
        let quorum = round.proposal.snapshot.quorum_required();
        let approval_set: BTreeSet<HarnessId> = round
            .votes
            .iter()
            .filter_map(|(id, v)| (v.decision == VoteDecision::Approve).then_some(*id))
            .collect();

        if approval_set.len() < quorum {
            return Err(DactError::QuorumNotReached(format!(
                "have {} approvals, require {}",
                approval_set.len(),
                quorum
            )));
        }

        let round = self.active_round.take().unwrap();
        let previous_epoch = self.active_epoch;
        let new_epoch = previous_epoch + 1;
        self.active_epoch = new_epoch;
        let commit = TopologyCommit {
            proposal_id: round.proposal.proposal_id,
            previous_epoch,
            new_epoch,
            manifest_hash: round.proposal.candidate.manifest_hash,
            approval_set,
            quorum_required: quorum,
            committed_at_ms,
        };
        self.history.push(commit.clone());
        Ok(commit)
    }

    /// Record peer adoption; peers unable to adopt enter RESYNC_REQUIRED or are excluded from active set.
    pub fn record_adoption(
        &mut self,
        peer: HarnessId,
        epoch: u64,
        adopted: bool,
    ) -> Result<AdoptionState, DactError> {
        if epoch != self.active_epoch {
            return Err(DactError::StaleEpoch(format!(
                "adoption epoch {epoch} != active_epoch {}",
                self.active_epoch
            )));
        }
        let state = if adopted {
            AdoptionState::Adopted
        } else {
            self.active_members.remove(&peer);
            AdoptionState::ResyncRequired
        };
        self.adoption_status.insert(peer, state);
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dact_core::TopologyId;
    use dact_topology_model::{TopologyEdge, TopologyMember};
    use uuid::Uuid;

    fn ordered_ids(n: usize) -> Vec<HarnessId> {
        (1..=n)
            .map(|i| HarnessId(Uuid::from_u128(i as u128)))
            .collect()
    }

    fn sample_manifest(sid: SessionId, epoch: u64, members: &[HarnessId]) -> TopologyManifest {
        let mems = members
            .iter()
            .map(|h| TopologyMember {
                harness_id: h.0,
                role: "peer".into(),
            })
            .collect();
        let edges = if members.len() >= 2 {
            vec![TopologyEdge {
                from: members[0].0,
                to: members[1].0,
                transport_profile: "tcp-tls".into(),
            }]
        } else {
            vec![]
        };
        TopologyManifest::build_canonical(
            TopologyId::new(),
            epoch,
            sid,
            1,
            mems,
            edges,
            vec!["policy/default".into()],
            serde_json::Map::new(),
        )
    }

    #[test]
    fn quorum_table_n1_through_n8() {
        let expected = [
            (1, 1),
            (2, 2),
            (3, 2),
            (4, 3),
            (5, 3),
            (6, 4),
            (7, 4),
            (8, 5),
        ];
        for (n, q) in expected {
            assert_eq!(strict_majority(n), q);
        }
    }

    #[test]
    fn snapshot_freezes_membership_votes_counter_deadline_and_timeout() {
        let peers = ordered_ids(3);
        let sid = SessionId::new();
        let initial_set: BTreeSet<HarnessId> = peers.iter().copied().collect();
        let mut engine = ConsensusEngine::new(sid, initial_set).unwrap();
        assert_eq!(engine.coordinator_id(), peers[0]);

        let cand1 = sample_manifest(sid, 1, &peers);
        let prop = engine
            .open_proposal(
                peers[0],
                0,
                cand1.clone(),
                ProposalUrgency::Normal,
                100,
                200,
                150,
            )
            .unwrap();

        // Concurrent proposal rejected
        assert!(matches!(
            engine.open_proposal(
                peers[0],
                0,
                cand1.clone(),
                ProposalUrgency::Normal,
                110,
                200,
                150
            ),
            Err(DactError::ProposalInProgress(_))
        ));

        // Mutating active members mid-round does not change frozen snapshot or admit peer[3] vote
        let peer4 = HarnessId(Uuid::from_u128(99));
        let mut expanded = peers.iter().copied().collect::<BTreeSet<_>>();
        expanded.insert(peer4);
        engine.set_active_members(expanded).unwrap();

        assert!(engine
            .record_vote(TopologyVote {
                proposal_id: prop.proposal_id,
                voter_id: peer4,
                manifest_hash: cand1.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: 120,
            })
            .is_err());

        // Single approval (peers[0]) is not quorum (need 2/3); timeout aborts and preserves epoch 0
        engine
            .record_vote(TopologyVote {
                proposal_id: prop.proposal_id,
                voter_id: peers[0],
                manifest_hash: cand1.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: 120,
            })
            .unwrap();
        assert!(!engine.quorum_met());
        assert_eq!(engine.abort_if_timed_out(201), Some(prop.proposal_id));
        assert_eq!(engine.active_epoch(), 0);

        // Round 2 with 4 peers (quorum 3): test counter-proposal deadline & immediate commit at quorum
        let peers4 = vec![peers[0], peers[1], peers[2], peer4];
        let cand2 = sample_manifest(sid, 1, &peers4);
        let prop2 = engine
            .open_proposal(
                peers[0],
                0,
                cand2.clone(),
                ProposalUrgency::EmergencyShared,
                300,
                400,
                340,
            )
            .unwrap();

        // Late counter-proposal rejected
        assert!(engine
            .submit_counter_proposal(CounterProposal {
                counter_id: ProposalId::new(),
                parent_proposal_id: prop2.proposal_id,
                base_epoch: 0,
                proposer_id: peers[1],
                candidate: cand2.clone(),
                submitted_at_ms: 350,
            })
            .is_err());

        // Valid counter-proposal before 340ms does not block quorum commit
        engine
            .submit_counter_proposal(CounterProposal {
                counter_id: ProposalId::new(),
                parent_proposal_id: prop2.proposal_id,
                base_epoch: 0,
                proposer_id: peers[1],
                candidate: cand2.clone(),
                submitted_at_ms: 330,
            })
            .unwrap();

        for voter in [peers[0], peers[1], peers[2]] {
            engine
                .record_vote(TopologyVote {
                    proposal_id: prop2.proposal_id,
                    voter_id: voter,
                    manifest_hash: cand2.manifest_hash.clone(),
                    decision: VoteDecision::Approve,
                    sent_at_ms: 335,
                })
                .unwrap();
        }
        // Conflicting duplicate vote rejected
        assert!(engine
            .record_vote(TopologyVote {
                proposal_id: prop2.proposal_id,
                voter_id: peers[1],
                manifest_hash: cand2.manifest_hash.clone(),
                decision: VoteDecision::Reject,
                sent_at_ms: 336,
            })
            .is_err());

        let commit = engine.commit_if_quorum(338).unwrap();
        assert_eq!(commit.new_epoch, 1);
        assert_eq!(engine.active_epoch(), 1);
    }
}
