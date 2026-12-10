//! Minimal operator CLI for DACT PoC status, envelope validation, and manifest validation.

use dact_core::{HarnessConfig, HarnessId, SessionId, TopologyId, PROTOCOL_VERSION};
use dact_protocol::{parse_envelope_body, parse_json_strict};
use dact_topology_model::{TopologyEdge, TopologyManifest, TopologyMember};
use uuid::Uuid;

fn build_demo_manifest() -> TopologyManifest {
    let a = Uuid::from_u128(10);
    let b = Uuid::from_u128(20);
    let c = Uuid::from_u128(30);
    let mut provenance = serde_json::Map::new();
    provenance.insert(
        "planner".into(),
        serde_json::Value::String("deterministic-rule-v1".into()),
    );
    provenance.insert("llm_used".into(), serde_json::Value::Bool(false));
    TopologyManifest::build_canonical(
        TopologyId(Uuid::from_u128(0xDACC_0001)),
        1,
        SessionId(Uuid::from_u128(0x5E55_0001)),
        1,
        vec![
            TopologyMember {
                harness_id: a,
                role: "coordinator".into(),
            },
            TopologyMember {
                harness_id: b,
                role: "peer".into(),
            },
            TopologyMember {
                harness_id: c,
                role: "peer".into(),
            },
        ],
        vec![
            TopologyEdge {
                from: a,
                to: b,
                transport_profile: "tcp-tls".into(),
            },
            TopologyEdge {
                from: b,
                to: c,
                transport_profile: "tcp-tls".into(),
            },
            TopologyEdge {
                from: c,
                to: a,
                transport_profile: "tcp-tls".into(),
            },
        ],
        vec!["policy/default".into()],
        provenance,
    )
}

fn run_with_args<I, S>(args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let argv: Vec<String> = args.into_iter().map(Into::into).collect();
    match argv.get(1).map(String::as_str) {
        Some("status") => {
            let cfg = HarnessConfig::safe_default(HarnessId::new());
            cfg.validate().map_err(|e| e.to_string())?;
            Ok(format!(
                "DACT CLI v{} | protocol={PROTOCOL_VERSION} | default_deny={} | discovery={} | listener={}",
                env!("CARGO_PKG_VERSION"),
                cfg.default_deny,
                cfg.discovery_enabled,
                cfg.listener_enabled
            ))
        }
        Some("validate-envelope") => {
            let json = argv
                .get(2)
                .ok_or_else(|| "missing envelope JSON argument".to_owned())?;
            let env = parse_envelope_body(json.as_bytes()).map_err(|e| e.to_string())?;
            Ok(format!("VALID_ENVELOPE type={:?}", env.message_type))
        }
        Some("demo-manifest") => {
            serde_json::to_string(&build_demo_manifest()).map_err(|e| e.to_string())
        }
        Some("validate-manifest") => {
            let json = argv
                .get(2)
                .ok_or_else(|| "missing manifest JSON argument".to_owned())?;
            let val = parse_json_strict(json.as_bytes()).map_err(|e| e.to_string())?;
            if !val.is_object() {
                return Err("top-level manifest JSON must be an object".to_owned());
            }
            let manifest: TopologyManifest =
                serde_json::from_value(val).map_err(|e| format!("manifest schema error: {e}"))?;
            manifest.validate(None, None).map_err(|e| e.to_string())?;
            Ok(format!(
                "VALID_MANIFEST epoch={} members={} edges={} hash={}",
                manifest.epoch,
                manifest.members.len(),
                manifest.edges.len(),
                manifest.manifest_hash
            ))
        }
        _ => Ok(
            "Usage: dact-cli <status | validate-envelope <json> | demo-manifest | validate-manifest <json>>"
                .to_owned(),
        ),
    }
}

fn main() {
    match run_with_args(std::env::args()) {
        Ok(msg) => println!("{msg}"),
        Err(err) => {
            eprintln!("error: {err}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_reports_safe_defaults_and_validates_envelope_and_manifest() {
        let out = run_with_args(["dact-cli", "status"]).unwrap();
        assert!(out.contains("default_deny=true"));
        assert!(out.contains("discovery=false"));
        assert!(out.contains("listener=false"));

        let sample = format!(
            r#"{{"protocol_version":"0.5","message_id":"{}","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{{}}}}"#,
            Uuid::new_v4()
        );
        let check = run_with_args(["dact-cli", "validate-envelope", &sample]).unwrap();
        assert!(check.contains("VALID_ENVELOPE"));

        let dup_key = format!(
            r#"{{"protocol_version":"0.5","protocol_version":"0.5","message_id":"{}","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{{}}}}"#,
            Uuid::new_v4()
        );
        assert!(run_with_args(["dact-cli", "validate-envelope", &dup_key]).is_err());

        let unknown_field = format!(
            r#"{{"protocol_version":"0.5","message_id":"{}","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{{}},"extra":1}}"#,
            Uuid::new_v4()
        );
        assert!(run_with_args(["dact-cli", "validate-envelope", &unknown_field]).is_err());

        let manifest_json = run_with_args(["dact-cli", "demo-manifest"]).unwrap();
        let manifest_check =
            run_with_args(["dact-cli", "validate-manifest", &manifest_json]).unwrap();
        assert!(manifest_check.contains("VALID_MANIFEST epoch=1 members=3 edges=3"));

        let tampered = manifest_json.replace("\"epoch\":1", "\"epoch\":99");
        assert!(run_with_args(["dact-cli", "validate-manifest", &tampered]).is_err());
    }
}
