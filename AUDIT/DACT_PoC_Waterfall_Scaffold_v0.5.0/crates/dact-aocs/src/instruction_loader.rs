//! Progressive loading of OPERASI.md indexes and capability-specific instructions.
//! Markdown is knowledge, not executable code and cannot grant permissions.
#[derive(Debug, Clone)]
pub struct InstructionBundle {
    pub capability_id: String,
    pub documents: Vec<String>,
}
