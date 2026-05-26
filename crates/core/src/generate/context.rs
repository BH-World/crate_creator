use crate::error::CoreError;
use std::collections::HashMap;

/// Trait for generating use case logic bodies via an external model.
pub trait LogicGenerator: Send + Sync {
    /// Generates Rust code for a use case body given a prompt.
    fn generate_logic(&self, prompt: &str) -> Result<String, CoreError>;
}

/// A generated domain entity with ordered fields.
#[derive(Debug, Clone)]
pub struct CreatedDomainEntity {
    pub name: String,
    /// Ordered (field_name, field_type) pairs matching generation order.
    pub fields: Vec<(String, String)>,
}

/// Permission enum names produced during domain generation.
#[derive(Debug, Clone)]
pub struct CreatedDomainPermissions {
    pub target_enum_name: String,
    pub action_enum_name: String,
}

/// Snapshot of all domain artifacts created during generation.
#[derive(Debug)]
pub struct CreatedDomains {
    pub entities: HashMap<String, CreatedDomainEntity>,
    pub permissions: Option<CreatedDomainPermissions>,
}

/// Context passed to all generator functions.
pub struct GenerateContext<'a> {
    pub crate_name: String,
    pub crate_path: String,
    pub created_domains: CreatedDomains,
    /// When `Some`, AI-assisted generation is active.
    pub logic_gen: Option<&'a dyn LogicGenerator>,
}

impl<'a> GenerateContext<'a> {
    /// Returns true if AI generation is available.
    pub fn ai_enabled(&self) -> bool {
        self.logic_gen.is_some()
    }
}
