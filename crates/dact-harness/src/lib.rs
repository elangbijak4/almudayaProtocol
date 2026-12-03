//! Agent Harness composition root for DACT v0.6 PoC.
//!
//! Invariant: The Agent is the Harness, not the Model.
//! The Harness owns identity, trust/revocation, peer directory, TLS/network sessions,
//! protocol framing/validation, policy authorization, topology consensus/runtime,
//! deterministic intelligence planning, and secret-safe audit logging.

use dact_core::{
    now_unix_ms, AuditEvent, AuditLog, AuditSeverity, CorrelationId, DactError, HandshakeRole,
    HarnessConfig, HarnessId, HarnessState, MessageId, PeerIdentity, ProposalId, SessionId,
};
use dact_handshake::{
    build_auth_result, build_capability_exchange, build_hello, build_session_established,
    compute_contract_hash, intersect_capabilities, AuthResultPayload, BaselineContract,
    CapabilityExchangePayload, HelloPayload, SessionEstablishedPayload,
};
use dact_intelligence::{IntelligencePlanner, PlanningContext, TopologyPlanAdvice};
use dact_intelligence_rule::DeterministicTopologyPlanner;
use dact_network::{connect_mtls, DactConnection, DactListener};
use dact_peer_directory::{PeerDirectory, PeerEntry};
use dact_policy::{LocalActionKind, PolicyEngine, PolicyOperation};
use dact_protocol::{DataPayload, Envelope, MessageType};
use dact_security::TrustBundle;
use dact_session_manager::SessionManager;
use dact_topology_consensus::{
    AdoptionState, ConsensusEngine, CounterProposal, ProposalUrgency, TopologyCommit,
    TopologyProposal, TopologyVote,
};
use dact_topology_model::TopologyManifest;
use dact_topology_runtime::{RuntimeHealth, TopologyRuntime};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, UnixTime};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsensusProposalWire {
    pub proposal: TopologyProposal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConsensusCommitWire {
    pub commit: TopologyCommit,
    pub manifest: TopologyManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopologyAdoptionWire {
    pub peer_id: uuid::Uuid,
    pub epoch: u64,
    pub adopted: bool,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct ShutdownReport {
    pub state: HarnessState,
    pub closed_sessions: usize,
    pub remaining_audit_events: usize,
}

/// Active DACT Agent Harness endpoint runtime.
pub struct Harness {
    config: HarnessConfig,
    state: Arc<Mutex<HarnessState>>,
    trust: TrustBundle,
    cert_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
    listener: Option<Arc<DactListener>>,
    connections: Arc<Mutex<BTreeMap<SessionId, Arc<Mutex<DactConnection>>>>>,
    peer_directory: Arc<Mutex<PeerDirectory>>,
    session_manager: Arc<Mutex<SessionManager>>,
    policy: Arc<Mutex<PolicyEngine>>,
    consensus: Arc<Mutex<Option<ConsensusEngine>>>,
    topology_runtime: Arc<Mutex<TopologyRuntime>>,
    planner: DeterministicTopologyPlanner,
    audit: AuditLog,
    tls_handshakes: Arc<AtomicU64>,
    protocol_handshakes: Arc<AtomicU64>,
}

impl Harness {
    /// Start a Harness after validating fail-closed config and fresh CRL/trust state.
    pub async fn start(
        config: HarnessConfig,
        trust: TrustBundle,
        cert_chain: Vec<CertificateDer<'static>>,
        private_key: PrivateKeyDer<'static>,
        policy: PolicyEngine,
    ) -> Result<Self, DactError> {
        config.validate()?;
        trust.validate_crl_freshness(UnixTime::now())?;
        if cert_chain.is_empty() {
            return Err(DactError::InvalidConfig(
                "local certificate chain cannot be empty".into(),
            ));
        }

        let tls_handshakes = Arc::new(AtomicU64::new(0));
        let io_timeout = Duration::from_millis(config.handshake_timeout_ms);
        let listener = if config.listener_enabled {
            let bind_addr = config
                .bind_address
                .as_deref()
                .ok_or_else(|| DactError::InvalidConfig("bind_address required".into()))?;
            let l = DactListener::bind(
                bind_addr,
                trust.clone(),
                cert_chain.clone(),
                private_key.clone_key(),
                tls_handshakes.clone(),
                io_timeout,
            )
            .await?;
            Some(Arc::new(l))
        } else {
            None
        };

        let initial_state = if listener.is_some() {
            HarnessState::ListeningOrConnecting
        } else {
            HarnessState::IdentityReady
        };

        let audit = AuditLog::new(2048);
        let mut details = serde_json::Map::new();
        details.insert(
            "default_deny".into(),
            serde_json::Value::Bool(config.default_deny),
        );
        details.insert(
            "discovery_enabled".into(),
            serde_json::Value::Bool(config.discovery_enabled),
        );
        audit.record(AuditEvent {
            event_id: MessageId::new(),
            timestamp_unix_ms: now_unix_ms(),
            severity: AuditSeverity::Info,
            event_type: "HARNESS_STARTED".into(),
            harness_id: config.harness_id,
            session_id: None,
            proposal_id: None,
            topology_epoch: Some(0),
            correlation_id: None,
            outcome: "OK".into(),
            safe_details: details,
        });

        let session_manager = SessionManager::new(
            config.max_inbound_sessions,
            config.max_outbound_sessions,
            config.max_queue_items_per_session,
        );

        Ok(Self {
            config,
            state: Arc::new(Mutex::new(initial_state)),
            trust,
            cert_chain,
            private_key,
            listener,
            connections: Arc::new(Mutex::new(BTreeMap::new())),
            peer_directory: Arc::new(Mutex::new(PeerDirectory::new(256))),
            session_manager: Arc::new(Mutex::new(session_manager)),
            policy: Arc::new(Mutex::new(policy)),
            consensus: Arc::new(Mutex::new(None)),
            topology_runtime: Arc::new(Mutex::new(TopologyRuntime::new("uninitialized"))),
            planner: DeterministicTopologyPlanner::new(),
            audit,
            tls_handshakes,
            protocol_handshakes: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn id(&self) -> HarnessId {
        self.config.harness_id
    }

    pub fn listener_addr(&self) -> Result<SocketAddr, DactError> {
        self.listener
            .as_ref()
            .ok_or_else(|| DactError::InvalidConfig("listener disabled".into()))?
            .local_addr()
    }

    pub fn tls_handshake_count(&self) -> u64 {
        self.tls_handshakes.load(Ordering::SeqCst)
    }

    pub fn protocol_handshake_count(&self) -> u64 {
        self.protocol_handshakes.load(Ordering::SeqCst)
    }

    pub fn audit_events(&self) -> Vec<AuditEvent> {
        self.audit.snapshot()
    }

    pub async fn peer_directory_snapshot(&self) -> Vec<PeerEntry> {
        self.peer_directory.lock().await.snapshot()
    }

    pub async fn active_topology_epoch(&self) -> u64 {
        self.topology_runtime.lock().await.active_epoch()
    }

    pub async fn active_topology(&self) -> Option<TopologyManifest> {
        self.topology_runtime
            .lock()
            .await
            .active_topology()
            .cloned()
    }

    pub async fn topology_health(&self) -> RuntimeHealth {
        self.topology_runtime.lock().await.health()
    }

    pub async fn baseline_contract_hash(&self) -> String {
        self.topology_runtime
            .lock()
            .await
            .baseline_contract_hash()
            .to_owned()
    }

    /// Connect outbound to an authenticated peer and run the one-time initial session handshake.
    pub async fn connect(
        &self,
        addr: SocketAddr,
        expected_peer: Option<HarnessId>,
    ) -> Result<(SessionId, PeerIdentity), DactError> {
        let io_timeout = Duration::from_millis(self.config.handshake_timeout_ms);
        let mut conn = connect_mtls(
            addr,
            self.trust.clone(),
            self.cert_chain.clone(),
            self.private_key.clone_key(),
            expected_peer,
            self.tls_handshakes.clone(),
            io_timeout,
        )
        .await?;

        let mut peer_id = conn.peer_identity().clone();
        self.policy
            .lock()
            .await
            .authorize_peer(peer_id.harness_id, PolicyOperation::Connect)?;

        // Initial handshake step 1: send HELLO
        conn.write_envelope(&build_hello(self.id(), HandshakeRole::Initiator)?)
            .await?;
        let auth_env = conn.read_envelope().await?;
        if auth_env.message_type != MessageType::AuthResult {
            return Err(DactError::InvalidProtocol("expected AUTH_RESULT".into()));
        }
        let auth: AuthResultPayload = auth_env.parse_payload()?;
        if !auth.accepted || auth.peer_harness_id != self.id().0 {
            return Err(DactError::Authentication(
                "remote rejected authentication".into(),
            ));
        }

        // Capabilities exchange
        let cap_env = conn.read_envelope().await?;
        if cap_env.message_type != MessageType::CapabilityExchange {
            return Err(DactError::InvalidProtocol(
                "expected peer CAPABILITY_EXCHANGE".into(),
            ));
        }
        let remote_caps: CapabilityExchangePayload = cap_env.parse_payload()?;
        let session_id = cap_env.session_id.map(SessionId).ok_or_else(|| {
            DactError::InvalidProtocol("missing session_id from responder".into())
        })?;
        conn.write_envelope(&build_capability_exchange(
            session_id,
            &self.config.capabilities,
        )?)
        .await?;

        let negotiated =
            intersect_capabilities(&self.config.capabilities, &remote_caps.capabilities)?;
        peer_id.capabilities = negotiated.clone();

        let contract = BaselineContract {
            session_id,
            local_id: self.id(),
            remote_id: peer_id.harness_id,
            negotiated_capabilities: negotiated,
            contract_hash: compute_contract_hash(
                session_id,
                self.id(),
                peer_id.harness_id,
                &remote_caps
                    .capabilities
                    .intersection(&self.config.capabilities)
                    .cloned()
                    .collect(),
            ),
        };

        let est_env = conn.read_envelope().await?;
        if est_env.message_type != MessageType::SessionEstablished {
            return Err(DactError::InvalidProtocol(
                "expected SESSION_ESTABLISHED".into(),
            ));
        }
        let est: SessionEstablishedPayload = est_env.parse_payload()?;
        if est.baseline_contract_hash != contract.contract_hash {
            return Err(DactError::Validation(
                "baseline contract hash mismatch".into(),
            ));
        }
        conn.write_envelope(&build_session_established(&contract)?)
            .await?;

        self.protocol_handshakes.fetch_add(1, Ordering::SeqCst);
        self.session_manager.lock().await.admit_session(
            session_id,
            peer_id.harness_id,
            HandshakeRole::Initiator,
            contract.contract_hash.clone(),
        )?;
        self.peer_directory.lock().await.upsert_authenticated(
            peer_id.clone(),
            addr.to_string(),
            now_unix_ms(),
            300_000,
        )?;
        self.connections
            .lock()
            .await
            .insert(session_id, Arc::new(Mutex::new(conn)));
        *self.state.lock().await = HarnessState::SessionActive;
        // Set baseline contract hash on runtime if first session
        {
            let mut rt = self.topology_runtime.lock().await;
            if rt.baseline_contract_hash() == "uninitialized" {
                *rt = TopologyRuntime::new(contract.contract_hash.clone());
            }
        }

        self.record_audit(
            AuditSeverity::Info,
            "SESSION_ESTABLISHED",
            Some(session_id),
            None,
            None,
            None,
            "OK",
            serde_json::Map::new(),
        );

        Ok((session_id, peer_id))
    }

    /// Accept one inbound mTLS 1.3 connection and complete the one-time initial session handshake.
    pub async fn accept(&self) -> Result<(SessionId, PeerIdentity), DactError> {
        let listener = self
            .listener
            .as_ref()
            .ok_or_else(|| DactError::InvalidConfig("listener disabled".into()))?;
        let mut conn = listener.accept().await?;
        let mut peer_id = conn.peer_identity().clone();
        self.policy
            .lock()
            .await
            .authorize_peer(peer_id.harness_id, PolicyOperation::Connect)?;

        let hello_env = conn.read_envelope().await?;
        if hello_env.message_type != MessageType::Hello {
            return Err(DactError::InvalidProtocol("expected HELLO".into()));
        }
        let hello: HelloPayload = hello_env.parse_payload()?;
        if hello.harness_id != peer_id.harness_id.0 || hello.alpn != "dact/0.5" {
            return Err(DactError::Authentication(
                "HELLO peer identity mismatch".into(),
            ));
        }

        conn.write_envelope(&build_auth_result(
            true,
            peer_id.harness_id,
            "mTLS verified",
        )?)
        .await?;

        let session_id = SessionId::new();
        conn.write_envelope(&build_capability_exchange(
            session_id,
            &self.config.capabilities,
        )?)
        .await?;

        let peer_cap_env = conn.read_envelope().await?;
        if peer_cap_env.message_type != MessageType::CapabilityExchange {
            return Err(DactError::InvalidProtocol(
                "expected peer CAPABILITY_EXCHANGE".into(),
            ));
        }
        let peer_caps: CapabilityExchangePayload = peer_cap_env.parse_payload()?;
        let negotiated =
            intersect_capabilities(&self.config.capabilities, &peer_caps.capabilities)?;
        peer_id.capabilities = negotiated.clone();

        let contract = BaselineContract {
            session_id,
            local_id: self.id(),
            remote_id: peer_id.harness_id,
            negotiated_capabilities: negotiated.clone(),
            contract_hash: compute_contract_hash(
                session_id,
                peer_id.harness_id,
                self.id(),
                &negotiated,
            ),
        };
        conn.write_envelope(&build_session_established(&contract)?)
            .await?;
        let peer_est = conn.read_envelope().await?;
        if peer_est.message_type != MessageType::SessionEstablished {
            return Err(DactError::InvalidProtocol(
                "expected peer SESSION_ESTABLISHED".into(),
            ));
        }

        self.protocol_handshakes.fetch_add(1, Ordering::SeqCst);
        self.session_manager.lock().await.admit_session(
            session_id,
            peer_id.harness_id,
            HandshakeRole::Responder,
            contract.contract_hash.clone(),
        )?;
        self.peer_directory.lock().await.upsert_authenticated(
            peer_id.clone(),
            "inbound-peer",
            now_unix_ms(),
            300_000,
        )?;
        self.connections
            .lock()
            .await
            .insert(session_id, Arc::new(Mutex::new(conn)));
        *self.state.lock().await = HarnessState::SessionActive;
        {
            let mut rt = self.topology_runtime.lock().await;
            if rt.baseline_contract_hash() == "uninitialized" {
                *rt = TopologyRuntime::new(contract.contract_hash.clone());
            }
        }

        self.record_audit(
            AuditSeverity::Info,
            "SESSION_ESTABLISHED",
            Some(session_id),
            None,
            None,
            None,
            "OK",
            serde_json::Map::new(),
        );

        Ok((session_id, peer_id))
    }

    /// Send an application DATA payload over an active authenticated session (zero LLM).
    pub async fn send_data(
        &self,
        session_id: SessionId,
        content_type: &str,
        raw: &[u8],
    ) -> Result<CorrelationId, DactError> {
        let peer_id = self.peer_for_session(session_id).await?;
        self.policy
            .lock()
            .await
            .authorize_peer(peer_id, PolicyOperation::SendData)?;
        let payload = DataPayload::from_bytes(content_type, raw)?;
        let corr = CorrelationId::new();
        let env = Envelope::from_payload(
            MessageType::Data,
            now_unix_ms(),
            Some(session_id),
            Some(corr),
            &payload,
        )?;
        self.write_to_session(session_id, &env).await?;
        Ok(corr)
    }

    /// Receive the next frame from `session_id`, validate, authorize, and dispatch.
    pub async fn receive_and_dispatch(&self, session_id: SessionId) -> Result<Envelope, DactError> {
        let env = self.read_from_session(session_id).await?;
        let peer_id = self.peer_for_session(session_id).await?;

        match env.message_type {
            MessageType::Data => {
                self.policy
                    .lock()
                    .await
                    .authorize_peer(peer_id, PolicyOperation::SendData)?;
                let payload: DataPayload = env.parse_payload()?;
                self.session_manager
                    .lock()
                    .await
                    .push_inbound_data(session_id, &payload)?;
            }
            MessageType::Ping => {
                let pong = Envelope::new(
                    MessageType::Pong,
                    now_unix_ms(),
                    Some(session_id),
                    env.correlation_id.map(CorrelationId),
                    serde_json::Map::new(),
                );
                self.write_to_session(session_id, &pong).await?;
            }
            MessageType::TopologyPropose | MessageType::EmergencySharedPropose => {
                self.policy
                    .lock()
                    .await
                    .authorize_peer(peer_id, PolicyOperation::ProposeTopology)?;
            }
            MessageType::TopologyVote => {
                self.policy
                    .lock()
                    .await
                    .authorize_peer(peer_id, PolicyOperation::VoteTopology)?;
                let vote: TopologyVote = env.parse_payload()?;
                if vote.voter_id != peer_id {
                    return Err(DactError::Unauthorized(
                        "vote voter_id does not match authenticated TLS peer".into(),
                    ));
                }
                if let Some(engine) = self.consensus.lock().await.as_mut() {
                    engine.record_vote(vote.clone())?;
                }
                self.record_audit(
                    AuditSeverity::Info,
                    "TOPOLOGY_VOTE_RECEIVED",
                    Some(session_id),
                    Some(vote.proposal_id),
                    None,
                    env.correlation_id.map(CorrelationId),
                    "OK",
                    serde_json::Map::new(),
                );
            }
            MessageType::TopologyCommit => {
                let wire: ConsensusCommitWire = env.parse_payload()?;
                let policy_guard = self.policy.lock().await;
                let mut rt = self.topology_runtime.lock().await;
                rt.apply_committed_topology(wire.manifest, &policy_guard, |_| Ok(()))?;
                let adopted = TopologyAdoptionWire {
                    peer_id: self.id().0,
                    epoch: wire.commit.new_epoch,
                    adopted: true,
                    reason: "staged and verified".into(),
                };
                let ack = Envelope::from_payload(
                    MessageType::TopologyAdopted,
                    now_unix_ms(),
                    Some(session_id),
                    Some(CorrelationId(wire.commit.proposal_id.0)),
                    &adopted,
                )?;
                drop(rt);
                drop(policy_guard);
                self.write_to_session(session_id, &ack).await?;
            }
            MessageType::Close => {
                self.session_manager
                    .lock()
                    .await
                    .close_session(session_id)?;
            }
            _ => {}
        }
        Ok(env)
    }

    pub async fn pop_inbound_data(&self, session_id: SessionId) -> Option<Vec<u8>> {
        self.session_manager
            .lock()
            .await
            .pop_inbound_data(session_id)
    }

    /// Initialize deterministic coordinator consensus engine for the given eligible cluster membership.
    pub async fn init_consensus(
        &self,
        coordinator_session: SessionId,
        eligible_members: BTreeSet<HarnessId>,
    ) -> Result<HarnessId, DactError> {
        let engine = ConsensusEngine::new(coordinator_session, eligible_members)?;
        let coord = engine.coordinator_id();
        *self.consensus.lock().await = Some(engine);
        Ok(coord)
    }

    /// Synthesize a deterministic topology proposal using the local zero-LLM rule planner
    /// and open a serialized consensus proposal round.
    pub async fn plan_and_open_proposal(
        &self,
        urgency: ProposalUrgency,
        created_at_ms: u64,
        deadline_ms: u64,
        counter_deadline_ms: u64,
    ) -> Result<(TopologyPlanAdvice, TopologyProposal), DactError> {
        if urgency == ProposalUrgency::EmergencyShared {
            self.policy
                .lock()
                .await
                .authorize_peer(self.id(), PolicyOperation::EmergencySharedPropose)
                .ok();
        }
        let mut guard = self.consensus.lock().await;
        let engine = guard
            .as_mut()
            .ok_or_else(|| DactError::Validation("consensus engine not initialized".into()))?;
        let ctx = PlanningContext {
            session_id: engine.session_id(),
            next_epoch: engine.active_epoch() + 1,
            membership_version: 1,
            members: engine.active_members().clone(),
            metrics: vec![],
            forbidden_edges: BTreeSet::new(),
        };
        let advice = self.planner.plan_topology(&ctx)?;
        let proposal = engine.open_proposal(
            self.id(),
            engine.active_epoch(),
            advice.manifest.clone(),
            urgency,
            created_at_ms,
            deadline_ms,
            counter_deadline_ms,
        )?;

        self.record_audit(
            AuditSeverity::Info,
            "TOPOLOGY_PROPOSED",
            Some(engine.session_id()),
            Some(proposal.proposal_id),
            Some(proposal.target_epoch),
            Some(CorrelationId(proposal.proposal_id.0)),
            "OPEN",
            serde_json::Map::new(),
        );
        Ok((advice, proposal))
    }

    /// Send an active proposal over a session to an authenticated peer.
    pub async fn send_proposal(
        &self,
        session_id: SessionId,
        proposal: &TopologyProposal,
    ) -> Result<(), DactError> {
        let msg_type = match proposal.urgency {
            ProposalUrgency::Normal => MessageType::TopologyPropose,
            ProposalUrgency::EmergencyShared => MessageType::EmergencySharedPropose,
        };
        let env = Envelope::from_payload(
            msg_type,
            now_unix_ms(),
            Some(session_id),
            Some(CorrelationId(proposal.proposal_id.0)),
            &ConsensusProposalWire {
                proposal: proposal.clone(),
            },
        )?;
        self.write_to_session(session_id, &env).await
    }

    /// Send a vote envelope over an established session (without redoing handshake).
    pub async fn send_vote(
        &self,
        session_id: SessionId,
        vote: &TopologyVote,
    ) -> Result<(), DactError> {
        let env = Envelope::from_payload(
            MessageType::TopologyVote,
            now_unix_ms(),
            Some(session_id),
            Some(CorrelationId(vote.proposal_id.0)),
            vote,
        )?;
        self.write_to_session(session_id, &env).await
    }

    pub async fn record_local_vote(&self, vote: TopologyVote) -> Result<usize, DactError> {
        let mut guard = self.consensus.lock().await;
        let engine = guard
            .as_mut()
            .ok_or_else(|| DactError::Validation("consensus not initialized".into()))?;
        engine.record_vote(vote)
    }

    pub async fn submit_counter_proposal(&self, cp: CounterProposal) -> Result<(), DactError> {
        let mut guard = self.consensus.lock().await;
        let engine = guard
            .as_mut()
            .ok_or_else(|| DactError::Validation("consensus not initialized".into()))?;
        engine.submit_counter_proposal(cp)
    }

    pub async fn abort_if_timed_out(&self, now_ms: u64) -> Option<ProposalId> {
        let mut guard = self.consensus.lock().await;
        let aborted = guard.as_mut().and_then(|e| e.abort_if_timed_out(now_ms));
        if let Some(pid) = aborted {
            self.record_audit(
                AuditSeverity::Warn,
                "TOPOLOGY_ABORTED_TIMEOUT",
                None,
                Some(pid),
                None,
                Some(CorrelationId(pid.0)),
                "ABORTED",
                serde_json::Map::new(),
            );
        }
        aborted
    }

    /// Commit active proposal when quorum is reached, validate & stage locally, and return commit.
    pub async fn commit_consensus_and_activate(
        &self,
        committed_at_ms: u64,
    ) -> Result<(TopologyCommit, TopologyManifest), DactError> {
        let candidate = {
            let guard = self.consensus.lock().await;
            let engine = guard
                .as_ref()
                .ok_or_else(|| DactError::Validation("consensus not initialized".into()))?;
            if !engine.quorum_met() {
                return Err(DactError::QuorumNotReached(
                    "strict majority quorum not reached".into(),
                ));
            }
            engine
                .active_proposal()
                .ok_or_else(|| DactError::Validation("no active proposal".into()))?
                .candidate
                .clone()
        };

        // Pre-validate & activate overlay runtime before finalizing commit
        let policy = self.policy.lock().await;
        let mut rt = self.topology_runtime.lock().await;
        rt.apply_committed_topology(candidate.clone(), &policy, |_| Ok(()))?;
        drop(rt);
        drop(policy);

        let mut guard = self.consensus.lock().await;
        let engine = guard
            .as_mut()
            .ok_or_else(|| DactError::Validation("consensus not initialized".into()))?;
        let commit = engine.commit_if_quorum(committed_at_ms)?;

        self.record_audit(
            AuditSeverity::Info,
            "TOPOLOGY_COMMITTED",
            Some(engine.session_id()),
            Some(commit.proposal_id),
            Some(commit.new_epoch),
            Some(CorrelationId(commit.proposal_id.0)),
            "COMMITTED",
            serde_json::Map::new(),
        );
        Ok((commit, candidate))
    }

    pub async fn send_commit(
        &self,
        session_id: SessionId,
        commit: &TopologyCommit,
        manifest: &TopologyManifest,
    ) -> Result<(), DactError> {
        let env = Envelope::from_payload(
            MessageType::TopologyCommit,
            now_unix_ms(),
            Some(session_id),
            Some(CorrelationId(commit.proposal_id.0)),
            &ConsensusCommitWire {
                commit: commit.clone(),
                manifest: manifest.clone(),
            },
        )?;
        self.write_to_session(session_id, &env).await
    }

    pub async fn record_peer_adoption(
        &self,
        peer: HarnessId,
        epoch: u64,
        adopted: bool,
    ) -> Result<AdoptionState, DactError> {
        let mut guard = self.consensus.lock().await;
        let engine = guard
            .as_mut()
            .ok_or_else(|| DactError::Validation("consensus not initialized".into()))?;
        let state = engine.record_adoption(peer, epoch, adopted)?;
        self.record_audit(
            if adopted {
                AuditSeverity::Info
            } else {
                AuditSeverity::Warn
            },
            "TOPOLOGY_ADOPTION",
            Some(engine.session_id()),
            None,
            Some(epoch),
            None,
            format!("{state:?}"),
            serde_json::Map::new(),
        );
        Ok(state)
    }

    /// Apply a pre-authorized Emergency Local Action without altering shared epoch or session contract.
    pub async fn apply_local_action(
        &self,
        kind: LocalActionKind,
        target: &str,
    ) -> Result<(), DactError> {
        let policy = self.policy.lock().await;
        let mut rt = self.topology_runtime.lock().await;
        rt.apply_local_action(kind.clone(), target, &policy)?;
        let epoch = rt.active_epoch();
        drop(rt);
        drop(policy);

        self.record_audit(
            AuditSeverity::SecurityCritical,
            "EMERGENCY_LOCAL_ACTION",
            None,
            None,
            Some(epoch),
            None,
            "EXECUTED",
            serde_json::Map::new(),
        );
        Ok(())
    }

    /// Emergency peer revocation: marks trust/CRL state, policy, directory, and terminates active sessions.
    pub async fn emergency_revoke_peer(&self, peer_id: HarnessId) -> Vec<SessionId> {
        self.trust.revoke_peer_emergency(peer_id);
        self.policy.lock().await.revoke_peer(peer_id);
        self.peer_directory.lock().await.mark_revoked(peer_id);
        let closed = self
            .session_manager
            .lock()
            .await
            .terminate_peer_sessions(peer_id);
        let mut conns = self.connections.lock().await;
        for sid in &closed {
            if let Some(c) = conns.remove(sid) {
                let _ = c.lock().await.shutdown().await;
            }
        }
        self.record_audit(
            AuditSeverity::SecurityCritical,
            "EMERGENCY_PEER_REVOCATION",
            None,
            None,
            None,
            None,
            format!("terminated {} sessions", closed.len()),
            serde_json::Map::new(),
        );
        closed
    }

    pub async fn shutdown(&self) -> ShutdownReport {
        *self.state.lock().await = HarnessState::Draining;
        let mut conns = self.connections.lock().await;
        let closed_sessions = conns.len();
        for (sid, conn) in std::mem::take(&mut *conns) {
            let _ = conn.lock().await.shutdown().await;
            let _ = self.session_manager.lock().await.close_session(sid);
        }
        *self.state.lock().await = HarnessState::Stopped;
        ShutdownReport {
            state: HarnessState::Stopped,
            closed_sessions,
            remaining_audit_events: self.audit.snapshot().len(),
        }
    }

    async fn write_to_session(
        &self,
        session_id: SessionId,
        env: &Envelope,
    ) -> Result<(), DactError> {
        let conn = {
            let conns = self.connections.lock().await;
            conns
                .get(&session_id)
                .cloned()
                .ok_or_else(|| DactError::Validation("unknown active session".into()))?
        };
        let mut guard = conn.lock().await;
        guard.write_envelope(env).await
    }

    async fn read_from_session(&self, session_id: SessionId) -> Result<Envelope, DactError> {
        let conn = {
            let conns = self.connections.lock().await;
            conns
                .get(&session_id)
                .cloned()
                .ok_or_else(|| DactError::Validation("unknown active session".into()))?
        };
        let mut guard = conn.lock().await;
        guard.read_envelope().await
    }

    async fn peer_for_session(&self, session_id: SessionId) -> Result<HarnessId, DactError> {
        let mgr = self.session_manager.lock().await;
        mgr.snapshot()
            .into_iter()
            .find(|(sid, _, _, _)| *sid == session_id)
            .map(|(_, pid, _, _)| pid)
            .ok_or_else(|| DactError::Validation("unknown session_id".into()))
    }

    #[allow(clippy::too_many_arguments)]
    fn record_audit(
        &self,
        severity: AuditSeverity,
        event_type: &str,
        session_id: Option<SessionId>,
        proposal_id: Option<ProposalId>,
        topology_epoch: Option<u64>,
        correlation_id: Option<CorrelationId>,
        outcome: impl Into<String>,
        safe_details: serde_json::Map<String, serde_json::Value>,
    ) {
        self.audit.record(AuditEvent {
            event_id: MessageId::new(),
            timestamp_unix_ms: now_unix_ms(),
            severity,
            event_type: event_type.to_owned(),
            harness_id: self.id(),
            session_id,
            proposal_id,
            topology_epoch,
            correlation_id,
            outcome: outcome.into(),
            safe_details,
        });
    }
}
