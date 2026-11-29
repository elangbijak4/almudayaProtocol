//! Resolve declared capability dependencies and version constraints.
#[derive(Debug, Clone)]
pub struct DependencyResolution {
    pub ordered_capabilities: Vec<String>,
    pub conflicts: Vec<String>,
}
