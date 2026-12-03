//! Bounded DACT Peer Directory distinguishing unverified candidates from authenticated peers.

use dact_core::{DactError, HarnessId, PeerIdentity, TrustStatus};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct PeerEntry {
    pub identity: PeerIdentity,
    pub endpoint: String,
    pub lease_expires_ms: u64,
    pub updated_at_ms: u64,
}

/// Bounded peer registry; prevents expired/revoked/unverified entries from acting as trusted peers.
#[derive(Debug, Clone)]
pub struct PeerDirectory {
    max_entries: usize,
    entries: BTreeMap<HarnessId, PeerEntry>,
}

impl PeerDirectory {
    pub fn new(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            entries: BTreeMap::new(),
        }
    }

    pub fn upsert_authenticated(
        &mut self,
        identity: PeerIdentity,
        endpoint: impl Into<String>,
        now_ms: u64,
        lease_ttl_ms: u64,
    ) -> Result<(), DactError> {
        if identity.trust_status != TrustStatus::TrustedAuthenticated {
            return Err(DactError::Authentication(
                "peer identity is not TrustedAuthenticated".into(),
            ));
        }
        if !self.entries.contains_key(&identity.harness_id)
            && self.entries.len() >= self.max_entries
        {
            return Err(DactError::CapacityExceeded(
                "peer directory entry limit reached".into(),
            ));
        }
        let id = identity.harness_id;
        self.entries.insert(
            id,
            PeerEntry {
                identity,
                endpoint: endpoint.into(),
                lease_expires_ms: now_ms.saturating_add(lease_ttl_ms),
                updated_at_ms: now_ms,
            },
        );
        Ok(())
    }

    pub fn mark_revoked(&mut self, id: HarnessId) {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.identity.trust_status = TrustStatus::Revoked;
        }
    }

    pub fn get_active(&self, id: HarnessId, now_ms: u64) -> Option<&PeerEntry> {
        self.entries.get(&id).filter(|e| {
            e.identity.trust_status == TrustStatus::TrustedAuthenticated
                && now_ms <= e.lease_expires_ms
        })
    }

    pub fn snapshot(&self) -> Vec<PeerEntry> {
        self.entries.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn rejects_expired_or_revoked_peers() {
        let mut dir = PeerDirectory::new(8);
        let id = HarnessId::new();
        let pid = PeerIdentity {
            harness_id: id,
            certificate_fingerprint: "abc".into(),
            uri_san: id.to_uri_san(),
            capabilities: BTreeSet::new(),
            trust_status: TrustStatus::TrustedAuthenticated,
        };
        dir.upsert_authenticated(pid, "127.0.0.1:9000", 100, 50)
            .unwrap();
        assert!(dir.get_active(id, 120).is_some());
        assert!(dir.get_active(id, 200).is_none());
        dir.mark_revoked(id);
        assert!(dir.get_active(id, 120).is_none());
    }
}
