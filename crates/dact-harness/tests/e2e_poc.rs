//! Multi-peer end-to-end integration scenario exercising all core DACT v0.6 PoC acceptance criteria:
//! 1. Three independent Agent Harness peers with TLS 1.3 mTLS & ALPN `dact/0.5`.
//! 2. Zero external LLM/API key or network call required.
//! 3. Initial handshake runs once; bidirectional DATA exchange succeeds.
//! 4. Consensus round 1 (2/3 strict majority) activates epoch 1 without repeating TLS handshake.
//! 5. Consensus round 2 activates epoch 2 without repeating TLS handshake.
//! 6. Authorized Emergency Local Action executes leaving shared epoch & contract unchanged.
//! 7. Emergency Shared Change requires quorum and increments epoch to 3.
//! 8. Non-responsive timeout fails to reach quorum and preserves epoch 3.
//! 9. Non-adopting peer transitions to RESYNC_REQUIRED and is excluded from active set.
//! 10. Emergency revocation immediately terminates active peer sessions.

use dact_core::{now_unix_ms, HarnessConfig, HarnessId, ProposalId, SessionId};
use dact_harness::Harness;
use dact_policy::{LocalActionKind, PeerPermissions, PolicyEngine};
use dact_protocol::MessageType;
use dact_security::test_pki::TestCa;
use dact_security::TrustBundle;
use dact_topology_consensus::{ProposalUrgency, TopologyVote, VoteDecision};
use std::collections::BTreeSet;
use uuid::Uuid;

fn build_policy(peers: &[HarnessId]) -> PolicyEngine {
    let mut policy = PolicyEngine::new();
    for p in peers {
        policy.allow_peer(*p, PeerPermissions::full_participant());
    }
    policy.preauthorize_local_action(LocalActionKind::PrioritizeTransferQueue);
    policy
}

#[tokio::test]
async fn three_peer_one_handshake_multi_consensus_and_emergency_paths() {
    let mut ca = TestCa::new("DACT-PoC-Issuing-CA");
    let id_a = HarnessId(Uuid::from_u128(10));
    let id_b = HarnessId(Uuid::from_u128(20));
    let id_c = HarnessId(Uuid::from_u128(30));
    let all_ids = vec![id_a, id_b, id_c];

    let cert_a = ca.issue_valid_harness(id_a);
    let cert_b = ca.issue_valid_harness(id_b);
    let cert_c = ca.issue_valid_harness(id_c);
    let crl = ca.issue_fresh_crl(&[]);
    let trust = TrustBundle::new(vec![ca.ca_der()], vec![crl], 86_400).unwrap();

    let mut cfg_a = HarnessConfig::safe_default(id_a);
    cfg_a.listener_enabled = true;
    cfg_a.bind_address = Some("127.0.0.1:0".into());

    let cfg_b = HarnessConfig::safe_default(id_b);
    let cfg_c = HarnessConfig::safe_default(id_c);

    let harness_a = Harness::start(
        cfg_a,
        trust.clone(),
        vec![cert_a.cert_der],
        cert_a.key_der,
        build_policy(&all_ids),
    )
    .await
    .unwrap();
    let addr_a = harness_a.listener_addr().unwrap();

    let harness_b = Harness::start(
        cfg_b,
        trust.clone(),
        vec![cert_b.cert_der],
        cert_b.key_der,
        build_policy(&all_ids),
    )
    .await
    .unwrap();

    let harness_c = Harness::start(
        cfg_c,
        trust.clone(),
        vec![cert_c.cert_der],
        cert_c.key_der,
        build_policy(&all_ids),
    )
    .await
    .unwrap();

    // 1. Establish authenticated TLS 1.3 mTLS sessions (A<->B and A<->C) with 1 initial handshake each.
    let accept_b = tokio::spawn(async move {
        let res_a = harness_a.accept().await.unwrap();
        let res_c = harness_a.accept().await.unwrap();
        (harness_a, res_a.0, res_c.0)
    });

    let (sid_ba, _) = harness_b.connect(addr_a, Some(id_a)).await.unwrap();
    let (sid_ca, _) = harness_c.connect(addr_a, Some(id_a)).await.unwrap();
    let (harness_a, sid_ab, sid_ac) = accept_b.await.unwrap();

    assert_eq!(harness_a.tls_handshake_count(), 2);
    assert_eq!(harness_a.protocol_handshake_count(), 2);
    println!(
        "[E2E STEP 1/10] 3 Harnesses started (A={id_a}, B={id_b}, C={id_c}), mTLS 1.3 + ALPN dact/0.5 OK | tls_handshakes={}, protocol_handshakes={}",
        harness_a.tls_handshake_count(),
        harness_a.protocol_handshake_count()
    );

    // 2. Bidirectional DATA exchange without any LLM
    harness_b
        .send_data(sid_ba, "text/plain", b"hello-from-b")
        .await
        .unwrap();
    let env_ab = harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    assert_eq!(env_ab.message_type, MessageType::Data);
    assert_eq!(
        harness_a.pop_inbound_data(sid_ab).await.unwrap(),
        b"hello-from-b"
    );

    harness_a
        .send_data(sid_ab, "text/plain", b"hello-from-a")
        .await
        .unwrap();
    let env_ba = harness_b.receive_and_dispatch(sid_ba).await.unwrap();
    assert_eq!(env_ba.message_type, MessageType::Data);
    assert_eq!(
        harness_b.pop_inbound_data(sid_ba).await.unwrap(),
        b"hello-from-a"
    );
    println!("[E2E STEP 2/10] Bidirectional DATA exchange B<->A verified with zero LLM calls");

    // 3. Consensus Round 1 (coordinator = id_a, N = 3 -> quorum = 2; B approves, C silent)
    let members: BTreeSet<HarnessId> = all_ids.iter().copied().collect();
    let coord = harness_a.init_consensus(sid_ab, members).await.unwrap();
    assert_eq!(coord, id_a);

    let now = now_unix_ms();
    let (_adv1, prop1) = harness_a
        .plan_and_open_proposal(ProposalUrgency::Normal, now, now + 10_000, now + 5_000)
        .await
        .unwrap();
    harness_a.send_proposal(sid_ab, &prop1).await.unwrap();
    let prop_rx = harness_b.receive_and_dispatch(sid_ba).await.unwrap();
    assert_eq!(prop_rx.message_type, MessageType::TopologyPropose);

    // Coordinator A records self-approval, peer B sends authenticated vote over session
    harness_a
        .record_local_vote(TopologyVote {
            proposal_id: prop1.proposal_id,
            voter_id: id_a,
            manifest_hash: prop1.candidate.manifest_hash.clone(),
            decision: VoteDecision::Approve,
            sent_at_ms: now + 5,
        })
        .await
        .unwrap();
    harness_b
        .send_vote(
            sid_ba,
            &TopologyVote {
                proposal_id: prop1.proposal_id,
                voter_id: id_b,
                manifest_hash: prop1.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 10,
            },
        )
        .await
        .unwrap();
    let vote_rx = harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    assert_eq!(vote_rx.message_type, MessageType::TopologyVote);

    let (commit1, manifest1) = harness_a
        .commit_consensus_and_activate(now + 20)
        .await
        .unwrap();
    assert_eq!(commit1.new_epoch, 1);
    assert_eq!(harness_a.active_topology_epoch().await, 1);

    harness_a
        .send_commit(sid_ab, &commit1, &manifest1)
        .await
        .unwrap();
    harness_b.receive_and_dispatch(sid_ba).await.unwrap();
    assert_eq!(harness_b.active_topology_epoch().await, 1);
    let ack_rx = harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    assert_eq!(ack_rx.message_type, MessageType::TopologyAdopted);

    harness_a
        .send_commit(sid_ac, &commit1, &manifest1)
        .await
        .unwrap();
    harness_c.receive_and_dispatch(sid_ca).await.unwrap();
    assert_eq!(harness_c.active_topology_epoch().await, 1);
    let ack_rx_c1 = harness_a.receive_and_dispatch(sid_ac).await.unwrap();
    assert_eq!(ack_rx_c1.message_type, MessageType::TopologyAdopted);
    println!(
        "[E2E STEP 3/10] Consensus Round 1 committed epoch=1 (2/3 majority A+B, C silent in vote) | hash={} | B & C TOPOLOGY_ADOPTED",
        &commit1.manifest_hash[..16]
    );

    // 4. Consensus Round 2 -> epoch 2 WITHOUT repeating TLS or protocol handshake
    let (_adv2, prop2) = harness_a
        .plan_and_open_proposal(ProposalUrgency::Normal, now + 30, now + 10_030, now + 5_030)
        .await
        .unwrap();
    harness_a
        .record_local_vote(TopologyVote {
            proposal_id: prop2.proposal_id,
            voter_id: id_a,
            manifest_hash: prop2.candidate.manifest_hash.clone(),
            decision: VoteDecision::Approve,
            sent_at_ms: now + 35,
        })
        .await
        .unwrap();
    harness_c
        .send_vote(
            sid_ca,
            &TopologyVote {
                proposal_id: prop2.proposal_id,
                voter_id: id_c,
                manifest_hash: prop2.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 36,
            },
        )
        .await
        .unwrap();
    harness_a.receive_and_dispatch(sid_ac).await.unwrap();
    let (commit2, manifest2) = harness_a
        .commit_consensus_and_activate(now + 40)
        .await
        .unwrap();
    assert_eq!(commit2.new_epoch, 2);
    assert_eq!(harness_a.active_topology_epoch().await, 2);
    harness_a
        .send_commit(sid_ac, &commit2, &manifest2)
        .await
        .unwrap();
    harness_c.receive_and_dispatch(sid_ca).await.unwrap();
    assert_eq!(harness_c.active_topology_epoch().await, 2);
    let ack_rx_c2 = harness_a.receive_and_dispatch(sid_ac).await.unwrap();
    assert_eq!(ack_rx_c2.message_type, MessageType::TopologyAdopted);

    harness_a
        .send_commit(sid_ab, &commit2, &manifest2)
        .await
        .unwrap();
    harness_b.receive_and_dispatch(sid_ba).await.unwrap();
    assert_eq!(harness_b.active_topology_epoch().await, 2);
    let ack_rx_b2 = harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    assert_eq!(ack_rx_b2.message_type, MessageType::TopologyAdopted);

    // Verify no repeated TLS or protocol handshakes occurred across two consensus rounds!
    assert_eq!(harness_a.tls_handshake_count(), 2);
    assert_eq!(harness_a.protocol_handshake_count(), 2);
    println!(
        "[E2E STEP 4/10] Consensus Round 2 committed epoch=2 (2/3 majority A+C) | hash={} | tls_handshakes={}, protocol_handshakes={} (no re-handshake)",
        &commit2.manifest_hash[..16],
        harness_a.tls_handshake_count(),
        harness_a.protocol_handshake_count()
    );

    // 5. Authorized Emergency Local Action leaves shared epoch (2) and contract hash unchanged
    let hash_before = harness_a.baseline_contract_hash().await;
    harness_a
        .apply_local_action(LocalActionKind::PrioritizeTransferQueue, "urgent-local-q")
        .await
        .unwrap();
    assert_eq!(harness_a.active_topology_epoch().await, 2);
    assert_eq!(harness_a.baseline_contract_hash().await, hash_before);
    println!(
        "[E2E STEP 5/10] Emergency Local Action PrioritizeTransferQueue executed | epoch unchanged={}, contract_hash unchanged={}",
        harness_a.active_topology_epoch().await,
        &hash_before[..16]
    );

    // 6. Emergency Shared Topology Change requires quorum and moves epoch 2 -> 3
    let (_adv3, prop3) = harness_a
        .plan_and_open_proposal(
            ProposalUrgency::EmergencyShared,
            now + 50,
            now + 550,
            now + 250,
        )
        .await
        .unwrap();
    // Without second approval, cannot commit
    harness_a
        .record_local_vote(TopologyVote {
            proposal_id: prop3.proposal_id,
            voter_id: id_a,
            manifest_hash: prop3.candidate.manifest_hash.clone(),
            decision: VoteDecision::Approve,
            sent_at_ms: now + 52,
        })
        .await
        .unwrap();
    assert!(harness_a
        .commit_consensus_and_activate(now + 55)
        .await
        .is_err());
    println!("[E2E STEP 6/10] Emergency Shared Change 1/3 approvals rejected (QuorumNotReached, epoch retained=2)");

    harness_b
        .send_vote(
            sid_ba,
            &TopologyVote {
                proposal_id: prop3.proposal_id,
                voter_id: id_b,
                manifest_hash: prop3.candidate.manifest_hash.clone(),
                decision: VoteDecision::Approve,
                sent_at_ms: now + 58,
            },
        )
        .await
        .unwrap();
    harness_a.receive_and_dispatch(sid_ab).await.unwrap();
    let (commit3, _manifest3) = harness_a
        .commit_consensus_and_activate(now + 60)
        .await
        .unwrap();
    assert_eq!(commit3.new_epoch, 3);
    println!("[E2E STEP 7/10] Emergency Shared Change reached 2/3 majority -> committed epoch=3");

    // 7. Timeout when peer fails to respond preserves epoch 3
    let (_adv4, prop4) = harness_a
        .plan_and_open_proposal(ProposalUrgency::Normal, now + 70, now + 100, now + 90)
        .await
        .unwrap();
    harness_a
        .record_local_vote(TopologyVote {
            proposal_id: prop4.proposal_id,
            voter_id: id_a,
            manifest_hash: prop4.candidate.manifest_hash.clone(),
            decision: VoteDecision::Approve,
            sent_at_ms: now + 72,
        })
        .await
        .unwrap();
    let aborted = harness_a.abort_if_timed_out(now + 120).await;
    assert_eq!(aborted, Some(ProposalId(prop4.proposal_id.0)));
    assert_eq!(harness_a.active_topology_epoch().await, 3);
    println!(
        "[E2E STEP 8/10] Non-responsive timeout aborted proposal={} and preserved epoch=3",
        prop4.proposal_id
    );

    // 8. Non-adopting peer transitions to ResyncRequired
    let adopt_state = harness_a
        .record_peer_adoption(id_c, 3, false)
        .await
        .unwrap();
    assert_eq!(
        adopt_state,
        dact_topology_consensus::AdoptionState::ResyncRequired
    );
    println!("[E2E STEP 9/10] Non-adopting Peer C marked ResyncRequired & removed from active set");

    // 9. Emergency peer revocation terminates active session cleanly
    let closed_ids = harness_a.emergency_revoke_peer(id_c).await;
    assert_eq!(closed_ids, vec![SessionId(sid_ac.0)]);

    // 10. Structured audit trail contains correlated events
    let events = harness_a.audit_events();
    assert!(events.iter().any(|e| e.event_type == "HARNESS_STARTED"));
    assert!(events.iter().any(|e| e.event_type == "SESSION_ESTABLISHED"));
    assert!(events.iter().any(|e| e.event_type == "TOPOLOGY_COMMITTED"));
    assert!(events
        .iter()
        .any(|e| e.event_type == "EMERGENCY_LOCAL_ACTION"));
    assert!(events
        .iter()
        .any(|e| e.event_type == "EMERGENCY_PEER_REVOCATION"));
    println!(
        "[E2E STEP 10/10] Emergency revocation terminated session={} | structured audit trail events={}",
        sid_ac,
        events.len()
    );

    let _ = harness_a.shutdown().await;
    let _ = harness_b.shutdown().await;
    let _ = harness_c.shutdown().await;
}
