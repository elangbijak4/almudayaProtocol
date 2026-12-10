//! Negative security & per-group isolation integration tests for DACT v0.6.0 Pass 2 remediation.

use dact_core::{
    now_unix_ms, DactError, HandshakeRole, HarnessConfig, HarnessId, ProposalId, TopologyId,
};
use dact_handshake::{
    build_capability_exchange, build_hello, CapabilityExchangePayload, SessionEstablishedPayload,
};
use dact_harness::Harness;
use dact_network::connect_mtls;
use dact_policy::{LocalActionKind, PeerPermissions, PolicyEngine};
use dact_protocol::{Envelope, MessageType};
use dact_security::test_pki::TestCa;
use dact_security::TrustBundle;
use dact_topology_consensus::{
    CounterProposal, MembershipSnapshot, ProposalState, ProposalUrgency, TopologyCommit,
    TopologyProposal, TopologyVote, VoteDecision,
};
use dact_topology_model::{TopologyEdge, TopologyManifest, TopologyMember};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

fn full_policy(peers: &[HarnessId]) -> PolicyEngine {
    let mut policy = PolicyEngine::new();
    for p in peers {
        policy.allow_peer(*p, PeerPermissions::full_participant());
    }
    policy.preauthorize_local_action(LocalActionKind::PrioritizeTransferQueue);
    policy
}

#[tokio::test]
async fn emergency_shared_propose_fails_closed_when_denied_by_policy() {
    let mut ca = TestCa::new("DACT-Sec-Test-CA-1");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let mut policy_a = PolicyEngine::new();
    let no_emergency_perms = PeerPermissions {
        can_connect: true,
        can_send_data: true,
        can_propose_topology: true,
        can_vote_topology: true,
        can_emergency_shared: false,
    };
    policy_a.allow_peer(id_a, no_emergency_perms.clone());
    policy_a.allow_peer(id_b, no_emergency_perms);

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        policy_a,
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let harness_b = Harness::start(
        HarnessConfig::safe_default(id_b),
        trust,
        vec![cert_b.cert_der],
        cert_b.key_der,
        full_policy(&[id_a, id_b]),
    )
    .await
    .unwrap();

    let accept_task = tokio::spawn(async move {
        let res = harness_a.accept().await.unwrap();
        (harness_a, res.0)
    });
    let (sid_ba, _) = harness_b.connect(addr_a, Some(id_a)).await.unwrap();
    let (harness_a, sid_ab) = accept_task.await.unwrap();

    let members: BTreeSet<HarnessId> = [id_a, id_b].into_iter().collect();
    harness_a
        .init_consensus(sid_ab, members.clone())
        .await
        .unwrap();

    let now = now_unix_ms();
    let local_err = harness_a
        .plan_and_open_proposal(ProposalUrgency::EmergencyShared, now, now + 500, now + 250)
        .await
        .unwrap_err();
    assert!(
        matches!(local_err, DactError::Unauthorized(_)),
        "expected Unauthorized on local emergency shared propose, got {local_err:?}"
    );

    // Inbound EmergencySharedPropose from peer B must check EmergencySharedPropose (not ProposeTopology)
    let manifest = TopologyManifest::build_canonical(
        TopologyId::new(),
        1,
        sid_ab,
        1,
        vec![
            TopologyMember {
                harness_id: id_a.0,
                role: "coordinator".into(),
            },
            TopologyMember {
                harness_id: id_b.0,
                role: "peer".into(),
            },
        ],
        vec![TopologyEdge {
            from: id_a.0,
            to: id_b.0,
            transport_profile: "tcp-tls".into(),
        }],
        vec!["policy/default".into()],
        serde_json::Map::new(),
    );
    let proposal = TopologyProposal {
        proposal_id: ProposalId::new(),
        session_id: sid_ab,
        base_epoch: 0,
        target_epoch: 1,
        snapshot: MembershipSnapshot::new(1, members).unwrap(),
        candidate: manifest,
        urgency: ProposalUrgency::EmergencyShared,
        created_at_ms: now,
        deadline_ms: now + 500,
        counter_deadline_ms: now + 250,
        proposer_id: id_b,
        state: ProposalState::Proposed,
    };
    harness_b.send_proposal(sid_ba, &proposal).await.unwrap();
    let remote_err = harness_a.receive_and_dispatch(sid_ab).await.unwrap_err();
    assert!(
        matches!(remote_err, DactError::Unauthorized(_)),
        "expected Unauthorized on remote EmergencySharedPropose, got {remote_err:?}"
    );

    let _ = harness_a.shutdown().await;
    let _ = harness_b.shutdown().await;
}

#[tokio::test]
async fn topology_commit_rejects_spoofed_coordinator_bad_hash_and_insufficient_quorum() {
    let mut ca = TestCa::new("DACT-Sec-Test-CA-2");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));
    let id_c = HarnessId(Uuid::from_u128(30));
    let all_ids = [id_a, id_b, id_c];

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let harness_b = Harness::start(
        HarnessConfig::safe_default(id_b),
        trust,
        vec![cert_b.cert_der],
        cert_b.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();

    let accept_task = tokio::spawn(async move {
        let res = harness_a.accept().await.unwrap();
        (harness_a, res.0)
    });
    let (sid_ba, _) = harness_b.connect(addr_a, Some(id_a)).await.unwrap();
    let (harness_a, sid_ab) = accept_task.await.unwrap();

    let manifest = TopologyManifest::build_canonical(
        TopologyId::new(),
        1,
        sid_ab,
        1,
        vec![
            TopologyMember {
                harness_id: id_a.0,
                role: "coordinator".into(),
            },
            TopologyMember {
                harness_id: id_b.0,
                role: "peer".into(),
            },
            TopologyMember {
                harness_id: id_c.0,
                role: "peer".into(),
            },
        ],
        vec![TopologyEdge {
            from: id_a.0,
            to: id_b.0,
            transport_profile: "tcp-tls".into(),
        }],
        vec!["policy/default".into()],
        serde_json::Map::new(),
    );

    let now = now_unix_ms();
    let valid_commit = TopologyCommit {
        proposal_id: ProposalId::new(),
        previous_epoch: 0,
        new_epoch: 1,
        manifest_hash: manifest.manifest_hash.clone(),
        approval_set: [id_a, id_b].into_iter().collect(),
        quorum_required: 2,
        committed_at_ms: now,
    };

    // 1. Non-coordinator peer B cannot issue TOPOLOGY_COMMIT
    harness_b
        .send_commit(sid_ba, &valid_commit, &manifest)
        .await
        .unwrap();
    let err_spoof = harness_a.receive_and_dispatch(sid_ab).await.unwrap_err();
    assert!(
        matches!(err_spoof, DactError::Unauthorized(_)),
        "expected Unauthorized for spoofed coordinator commit, got {err_spoof:?}"
    );
    assert_eq!(harness_a.active_topology_epoch().await, 0);

    // 2. Coordinator A sending commit with mismatched manifest_hash is rejected
    let mut bad_hash_commit = valid_commit.clone();
    bad_hash_commit.manifest_hash = "0".repeat(64);
    harness_a
        .send_commit(sid_ab, &bad_hash_commit, &manifest)
        .await
        .unwrap();
    let err_hash = harness_b.receive_and_dispatch(sid_ba).await.unwrap_err();
    assert!(
        matches!(err_hash, DactError::Validation(_)),
        "expected Validation for mismatched manifest_hash, got {err_hash:?}"
    );
    assert_eq!(harness_b.active_topology_epoch().await, 0);

    // 3. Coordinator A sending commit with 1/3 approvals (below strict majority 2) is rejected
    let mut low_quorum_commit = valid_commit.clone();
    low_quorum_commit.approval_set = [id_a].into_iter().collect();
    harness_a
        .send_commit(sid_ab, &low_quorum_commit, &manifest)
        .await
        .unwrap();
    let err_quorum = harness_b.receive_and_dispatch(sid_ba).await.unwrap_err();
    assert!(
        matches!(err_quorum, DactError::QuorumNotReached(_)),
        "expected QuorumNotReached for 1/3 approvals, got {err_quorum:?}"
    );
    assert_eq!(harness_b.active_topology_epoch().await, 0);

    // 4. Coordinator A sending commit with non-member voter in approval_set is rejected
    let mut non_member_commit = valid_commit;
    non_member_commit.approval_set = [id_a, HarnessId::new()].into_iter().collect();
    harness_a
        .send_commit(sid_ab, &non_member_commit, &manifest)
        .await
        .unwrap();
    let err_voter = harness_b.receive_and_dispatch(sid_ba).await.unwrap_err();
    assert!(
        matches!(err_voter, DactError::Unauthorized(_)),
        "expected Unauthorized for non-member voter, got {err_voter:?}"
    );
    assert_eq!(harness_b.active_topology_epoch().await, 0);

    let _ = harness_a.shutdown().await;
    let _ = harness_b.shutdown().await;
}

#[tokio::test]
async fn accept_rejects_mismatched_session_established_contract_hash() {
    let mut ca = TestCa::new("DACT-Sec-Test-CA-3");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        full_policy(&[id_a, id_b]),
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let accept_task = tokio::spawn(async move { harness_a.accept().await });

    let mut conn = connect_mtls(
        addr_a,
        trust,
        vec![cert_b.cert_der],
        cert_b.key_der,
        Some(id_a),
        Arc::new(AtomicU64::new(0)),
        Duration::from_secs(5),
    )
    .await
    .unwrap();

    conn.write_envelope(&build_hello(id_b, HandshakeRole::Initiator).unwrap())
        .await
        .unwrap();
    let auth_env = conn.read_envelope().await.unwrap();
    assert_eq!(auth_env.message_type, MessageType::AuthResult);

    let cap_env = conn.read_envelope().await.unwrap();
    assert_eq!(cap_env.message_type, MessageType::CapabilityExchange);
    let cap_payload: CapabilityExchangePayload = cap_env.parse_payload().unwrap();
    let sid = dact_core::SessionId(cap_env.session_id.unwrap());

    conn.write_envelope(&build_capability_exchange(sid, &cap_payload.capabilities).unwrap())
        .await
        .unwrap();

    let est_env = conn.read_envelope().await.unwrap();
    assert_eq!(est_env.message_type, MessageType::SessionEstablished);

    let tampered = SessionEstablishedPayload {
        session_id: sid.0,
        baseline_contract_hash: "tampered-contract-hash".into(),
        negotiated_capabilities: cap_payload.capabilities,
    };
    let tampered_env = Envelope::from_payload(
        MessageType::SessionEstablished,
        now_unix_ms(),
        Some(sid),
        None,
        &tampered,
    )
    .unwrap();
    conn.write_envelope(&tampered_env).await.unwrap();

    let accept_res = accept_task.await.unwrap();
    assert!(
        matches!(accept_res, Err(DactError::Validation(_))),
        "expected Validation error on mismatched SESSION_ESTABLISHED contract hash, got {accept_res:?}"
    );
}

#[tokio::test]
async fn per_group_topology_and_session_contract_isolation() {
    let mut ca = TestCa::new("DACT-Sec-Test-CA-4");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));
    let id_c = HarnessId(Uuid::from_u128(30));
    let all_ids = [id_a, id_b, id_c];

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let cert_c = ca.issue_valid_harness(id_c);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let harness_b = Harness::start(
        HarnessConfig::safe_default(id_b),
        trust.clone(),
        vec![cert_b.cert_der],
        cert_b.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();
    let harness_c = Harness::start(
        HarnessConfig::safe_default(id_c),
        trust,
        vec![cert_c.cert_der],
        cert_c.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();

    let accept_task = tokio::spawn(async move {
        let (sid1, _) = harness_a.accept().await.unwrap();
        let (sid2, _) = harness_a.accept().await.unwrap();
        (harness_a, sid1, sid2)
    });

    let (sid_ba, _) = harness_b.connect(addr_a, Some(id_a)).await.unwrap();
    let (_sid_ca, _) = harness_c.connect(addr_a, Some(id_a)).await.unwrap();
    let (harness_a, sid_ab, sid_ac) = accept_task.await.unwrap();

    let contract_ab = harness_a
        .session_baseline_contract_hash(sid_ab)
        .await
        .unwrap();
    let contract_ac = harness_a
        .session_baseline_contract_hash(sid_ac)
        .await
        .unwrap();
    assert_ne!(contract_ab, contract_ac);

    // Initialize two isolated consensus groups on Harness A
    harness_a
        .init_consensus(sid_ab, [id_a, id_b].into_iter().collect())
        .await
        .unwrap();
    harness_a
        .init_consensus(sid_ac, [id_a, id_c].into_iter().collect())
        .await
        .unwrap();

    let now = now_unix_ms();
    let (_adv, prop_ab) = harness_a
        .plan_and_open_proposal_for(
            sid_ab,
            ProposalUrgency::Normal,
            now,
            now + 5_000,
            now + 2_500,
        )
        .await
        .unwrap();
    harness_a
        .record_local_vote_for(
            sid_ab,
            TopologyVote {
                proposal_id: prop_ab.proposal_id,
                voter_id: id_a,
                manifest_hash: prop_ab.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 5,
            },
        )
        .await
        .unwrap();
    harness_b
        .send_vote(
            sid_ba,
            &TopologyVote {
                proposal_id: prop_ab.proposal_id,
                voter_id: id_b,
                manifest_hash: prop_ab.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 10,
            },
        )
        .await
        .unwrap();
    harness_a.receive_and_dispatch(sid_ab).await.unwrap();

    let (commit_ab, _) = harness_a
        .commit_consensus_and_activate_for(sid_ab, now + 20)
        .await
        .unwrap();
    assert_eq!(commit_ab.new_epoch, 1);

    harness_a
        .apply_local_action_for(
            sid_ab,
            LocalActionKind::PrioritizeTransferQueue,
            "queue-group-ab",
        )
        .await
        .unwrap();

    // Group AB advanced to epoch 1 while Group AC remains completely isolated at epoch 0
    assert_eq!(harness_a.active_topology_epoch_for(sid_ab).await, 1);
    assert_eq!(harness_a.active_topology_epoch_for(sid_ac).await, 0);
    assert!(harness_a.active_topology_for(sid_ac).await.is_none());
    assert_eq!(
        harness_a.baseline_contract_hash_for(sid_ab).await,
        Some(contract_ab)
    );
    assert_eq!(
        harness_a.baseline_contract_hash_for(sid_ac).await,
        Some(contract_ac)
    );

    let _ = harness_a.shutdown().await;
    let _ = harness_b.shutdown().await;
    let _ = harness_c.shutdown().await;
}

#[tokio::test]
async fn counter_proposal_wire_path_enforces_identity_deadline_and_non_blocking_commit() {
    let mut ca = TestCa::new("DACT-Sec-Test-CA-5");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));
    let all_ids = [id_a, id_b];

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let harness_b = Harness::start(
        HarnessConfig::safe_default(id_b),
        trust,
        vec![cert_b.cert_der],
        cert_b.key_der,
        full_policy(&all_ids),
    )
    .await
    .unwrap();

    let accept_task = tokio::spawn(async move {
        let res = harness_a.accept().await.unwrap();
        (harness_a, res.0)
    });
    let (sid_ba, _) = harness_b.connect(addr_a, Some(id_a)).await.unwrap();
    let (harness_a, sid_ab) = accept_task.await.unwrap();

    harness_a
        .init_consensus(sid_ab, [id_a, id_b].into_iter().collect())
        .await
        .unwrap();

    let now = now_unix_ms();
    let (_adv, prop) = harness_a
        .plan_and_open_proposal(ProposalUrgency::Normal, now, now + 5_000, now + 1_000)
        .await
        .unwrap();

    let alt_manifest = TopologyManifest::build_canonical(
        TopologyId::new(),
        1,
        sid_ab,
        1,
        vec![
            TopologyMember {
                harness_id: id_a.0,
                role: "coordinator".into(),
            },
            TopologyMember {
                harness_id: id_b.0,
                role: "peer".into(),
            },
        ],
        vec![TopologyEdge {
            from: id_b.0,
            to: id_a.0,
            transport_profile: "tcp-tls".into(),
        }],
        vec!["policy/default".into()],
        serde_json::Map::new(),
    );

    // 1. Spoofed proposer_id rejected against authenticated TLS peer
    let spoofed_cp = CounterProposal {
        counter_id: ProposalId::new(),
        parent_proposal_id: prop.proposal_id,
        base_epoch: 0,
        proposer_id: id_a,
        candidate: alt_manifest.clone(),
        submitted_at_ms: now + 100,
    };
    harness_b
        .send_counter_proposal(sid_ba, &spoofed_cp)
        .await
        .unwrap();
    let err_spoof = harness_a.receive_and_dispatch(sid_ab).await.unwrap_err();
    assert!(
        matches!(err_spoof, DactError::Unauthorized(_)),
        "expected Unauthorized for spoofed counter-proposal proposer_id, got {err_spoof:?}"
    );

    // 2. Late counter-proposal after counter_deadline_ms rejected
    let late_cp = CounterProposal {
        counter_id: ProposalId::new(),
        parent_proposal_id: prop.proposal_id,
        base_epoch: 0,
        proposer_id: id_b,
        candidate: alt_manifest.clone(),
        submitted_at_ms: now + 1_500,
    };
    harness_b
        .send_counter_proposal(sid_ba, &late_cp)
        .await
        .unwrap();
    let err_late = harness_a.receive_and_dispatch(sid_ab).await.unwrap_err();
    assert!(
        matches!(err_late, DactError::Timeout(_)),
        "expected Timeout for late counter-proposal, got {err_late:?}"
    );

    // 3. Valid time-bounded counter-proposal accepted and does NOT block quorum commit
    let valid_cp = CounterProposal {
        counter_id: ProposalId::new(),
        parent_proposal_id: prop.proposal_id,
        base_epoch: 0,
        proposer_id: id_b,
        candidate: alt_manifest,
        submitted_at_ms: now + 200,
    };
    harness_b
        .send_counter_proposal(sid_ba, &valid_cp)
        .await
        .unwrap();
    let cp_env = harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    assert_eq!(cp_env.message_type, MessageType::TopologyCounterPropose);

    harness_a
        .record_local_vote(TopologyVote {
            proposal_id: prop.proposal_id,
            voter_id: id_a,
            manifest_hash: prop.candidate.manifest_hash.clone(),
            decision: VoteDecision::Approve,
            sent_at_ms: now + 250,
        })
        .await
        .unwrap();
    harness_b
        .send_vote(
            sid_ba,
            &TopologyVote {
                proposal_id: prop.proposal_id,
                voter_id: id_b,
                manifest_hash: prop.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 260,
            },
        )
        .await
        .unwrap();
    harness_a.receive_and_dispatch(sid_ab).await.unwrap();

    let (commit, _) = harness_a
        .commit_consensus_and_activate(now + 300)
        .await
        .unwrap();
    assert_eq!(commit.new_epoch, 1);
    assert_eq!(harness_a.active_topology_epoch().await, 1);

    let _ = harness_a.shutdown().await;
    let _ = harness_b.shutdown().await;
}
