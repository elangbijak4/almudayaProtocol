//! Event-driven workflow coordination. Never place LLM inference in packet hot paths.
#[derive(Debug, Clone)]
pub struct WorkflowRequest {
    pub event_id: String,
    pub capability_id: String,
    pub idempotency_key: String,
}
