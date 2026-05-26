use super::{CrateAdapter, CrateApplication, CrateDomain, CrateInfrastructure};

/// The complete intermediate representation of a crate to be generated.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CrateGraph {
    pub name: String,
    pub path: String,
    pub adapters: Vec<CrateAdapter>,
    pub domains: Vec<CrateDomain>,
    pub applications: Vec<CrateApplication>,
    pub infrastructures: Vec<CrateInfrastructure>,
}
