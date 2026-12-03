//! Minimal operator CLI for DACT PoC status and bounded protocol envelope validation.

use dact_core::{HarnessConfig, HarnessId, PROTOCOL_VERSION};
use dact_protocol::parse_envelope_body;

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
        _ => Ok("Usage: dact-cli <status | validate-envelope <json>>".to_owned()),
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
    use uuid::Uuid;

    #[test]
    fn status_reports_safe_defaults_and_validates_envelope() {
        let out = run_with_args(["dact-cli", "status"]).unwrap();
        assert!(out.contains("default_deny=true"));
        assert!(out.contains("discovery=false"));

        let sample = format!(
            r#"{{"protocol_version":"0.5","message_id":"{}","message_type":"PING","sent_at_unix_ms":1,"session_id":null,"payload":{{}}}}"#,
            Uuid::new_v4()
        );
        let check = run_with_args(["dact-cli", "validate-envelope", &sample]).unwrap();
        assert!(check.contains("VALID_ENVELOPE"));
    }
}
