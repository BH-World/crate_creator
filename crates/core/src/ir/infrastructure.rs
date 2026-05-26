/// A PostgreSQL entity with ordered fields (order preserved for SQL generation).
#[derive(Debug, Clone)]
pub struct PsqlEntity {
    pub name: String,
    /// Ordered list of (field_name, field_type) pairs.
    pub fields: Vec<(String, String)>,
}

impl PsqlEntity {
    /// Returns the entity name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A PostgreSQL storage configuration.
#[derive(Debug, Clone)]
pub struct PsqlStorage {
    pub entities: Vec<PsqlEntity>,
}

/// Supported storage backends.
#[derive(Debug, Clone)]
pub enum StorageKind {
    Psql(PsqlStorage),
}

/// The infrastructure layer configuration.
#[derive(Debug, Clone)]
pub struct CrateInfrastructure {
    pub storages: Vec<StorageKind>,
}
