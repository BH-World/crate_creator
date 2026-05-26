use std::collections::HashMap;

/// A domain entity with named fields.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DomainEntity {
    pub name: String,
    pub fields: HashMap<String, String>,
}

impl DomainEntity {
    /// Returns the entity name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Permission targets and actions for the domain.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DomainPermissions {
    pub targets: Vec<String>,
    pub actions: Vec<String>,
}

/// The domain layer: entities and optional permissions.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CrateDomain {
    pub entities: Vec<DomainEntity>,
    pub permissions: Option<DomainPermissions>,
}
