//! Bounded, isolated, many-to-many session manager supporting independent inbound `N`
//! and outbound `M` session quotas and bounded per-session application DATA queues.

use dact_core::{DactError, HandshakeRole, HarnessId, SessionId, SessionState};
use dact_protocol::DataPayload;
use std::collections::{BTreeMap, VecDeque};

/// Per-session isolated record.
#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub session_id: SessionId,
    pub peer_id: HarnessId,
    pub role: HandshakeRole,
    pub state: SessionState,
    pub baseline_contract_hash: String,
    pub inbound_data_queue: VecDeque<Vec<u8>>,
    pub max_queue_items: usize,
}

/// Manages session admission quotas (`N` inbound, `M` outbound), queues, and revocation termination.
#[derive(Debug)]
pub struct SessionManager {
    max_inbound: usize,
    max_outbound: usize,
    max_queue_items: usize,
    sessions: BTreeMap<SessionId, SessionRecord>,
}

impl SessionManager {
    pub fn new(max_inbound: usize, max_outbound: usize, max_queue_items: usize) -> Self {
        Self {
            max_inbound,
            max_outbound,
            max_queue_items,
            sessions: BTreeMap::new(),
        }
    }

    pub fn inbound_count(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| s.role == HandshakeRole::Responder && s.state != SessionState::Closed)
            .count()
    }

    pub fn outbound_count(&self) -> usize {
        self.sessions
            .values()
            .filter(|s| s.role == HandshakeRole::Initiator && s.state != SessionState::Closed)
            .count()
    }

    /// Admit a new authenticated session enforcing independent inbound `N` and outbound `M` limits.
    pub fn admit_session(
        &mut self,
        session_id: SessionId,
        peer_id: HarnessId,
        role: HandshakeRole,
        baseline_contract_hash: String,
    ) -> Result<(), DactError> {
        match role {
            HandshakeRole::Responder if self.inbound_count() >= self.max_inbound => {
                return Err(DactError::CapacityExceeded(format!(
                    "inbound session cap {} reached",
                    self.max_inbound
                )));
            }
            HandshakeRole::Initiator if self.outbound_count() >= self.max_outbound => {
                return Err(DactError::CapacityExceeded(format!(
                    "outbound session cap {} reached",
                    self.max_outbound
                )));
            }
            _ => {}
        }

        self.sessions.insert(
            session_id,
            SessionRecord {
                session_id,
                peer_id,
                role,
                state: SessionState::Active,
                baseline_contract_hash,
                inbound_data_queue: VecDeque::new(),
                max_queue_items: self.max_queue_items,
            },
        );
        Ok(())
    }

    /// Enqueue decoded DATA bytes enforcing per-session queue capacity backpressure (never cross-session).
    pub fn push_inbound_data(
        &mut self,
        session_id: SessionId,
        payload: &DataPayload,
    ) -> Result<(), DactError> {
        let bytes = payload.decode_bytes()?;
        let rec = self
            .sessions
            .get_mut(&session_id)
            .ok_or_else(|| DactError::Validation("unknown session_id".into()))?;
        if rec.state != SessionState::Active {
            return Err(DactError::Validation("session is not active".into()));
        }
        if rec.inbound_data_queue.len() >= rec.max_queue_items {
            return Err(DactError::CapacityExceeded(format!(
                "session {session_id} DATA queue full (cap={})",
                rec.max_queue_items
            )));
        }
        rec.inbound_data_queue.push_back(bytes);
        Ok(())
    }

    pub fn pop_inbound_data(&mut self, session_id: SessionId) -> Option<Vec<u8>> {
        self.sessions
            .get_mut(&session_id)
            .and_then(|s| s.inbound_data_queue.pop_front())
    }

    pub fn close_session(&mut self, session_id: SessionId) -> Result<(), DactError> {
        let rec = self
            .sessions
            .get_mut(&session_id)
            .ok_or_else(|| DactError::Validation("unknown session_id".into()))?;
        rec.inbound_data_queue.clear();
        rec.state = SessionState::Closed;
        Ok(())
    }

    /// Immediately terminate all active sessions belonging to a revoked peer.
    pub fn terminate_peer_sessions(&mut self, peer_id: HarnessId) -> Vec<SessionId> {
        let mut terminated = Vec::new();
        for (sid, rec) in &mut self.sessions {
            if rec.peer_id == peer_id && rec.state != SessionState::Closed {
                rec.inbound_data_queue.clear();
                rec.state = SessionState::Closed;
                terminated.push(*sid);
            }
        }
        terminated
    }

    pub fn snapshot(&self) -> Vec<(SessionId, HarnessId, HandshakeRole, SessionState)> {
        self.sessions
            .values()
            .map(|r| (r.session_id, r.peer_id, r.role, r.state))
            .collect()
    }

    pub fn baseline_contract_hash(&self, session_id: SessionId) -> Option<&str> {
        self.sessions
            .get(&session_id)
            .map(|r| r.baseline_contract_hash.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_independent_inbound_outbound_caps_backpressure_and_revocation() {
        let mut mgr = SessionManager::new(3, 2, 2);
        let peer_a = HarnessId::new();
        let peer_b = HarnessId::new();

        // Fill 3 inbound sessions
        let mut in_ids = Vec::new();
        for idx in 0..3 {
            let sid = SessionId::new();
            mgr.admit_session(sid, peer_a, HandshakeRole::Responder, format!("c-in-{idx}"))
                .unwrap();
            in_ids.push(sid);
        }
        assert!(mgr
            .admit_session(
                SessionId::new(),
                peer_a,
                HandshakeRole::Responder,
                "c".into()
            )
            .is_err());

        // Outbound quota M=2 remains independent
        let out1 = SessionId::new();
        let out2 = SessionId::new();
        mgr.admit_session(out1, peer_b, HandshakeRole::Initiator, "c-out-1".into())
            .unwrap();
        mgr.admit_session(out2, peer_b, HandshakeRole::Initiator, "c-out-2".into())
            .unwrap();
        assert_eq!(mgr.baseline_contract_hash(in_ids[0]), Some("c-in-0"));
        assert_eq!(mgr.baseline_contract_hash(out1), Some("c-out-1"));
        assert_eq!(mgr.baseline_contract_hash(out2), Some("c-out-2"));
        assert_eq!(mgr.baseline_contract_hash(SessionId::new()), None);
        assert!(mgr
            .admit_session(
                SessionId::new(),
                peer_b,
                HandshakeRole::Initiator,
                "c".into()
            )
            .is_err());

        // Bounded queue backpressure (cap = 2) isolated per session
        let p = DataPayload::from_bytes("text/plain", b"one").unwrap();
        mgr.push_inbound_data(in_ids[0], &p).unwrap();
        mgr.push_inbound_data(in_ids[0], &p).unwrap();
        assert!(mgr.push_inbound_data(in_ids[0], &p).is_err());
        assert!(mgr.pop_inbound_data(in_ids[1]).is_none());

        // Revocation terminates peer_a sessions without terminating peer_b sessions
        let closed = mgr.terminate_peer_sessions(peer_a);
        assert_eq!(closed.len(), 3);
        assert_eq!(mgr.outbound_count(), 2);
    }
}
