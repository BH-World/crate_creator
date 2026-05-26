use std::collections::HashSet;

use crate::{
    error::ValidationError,
    ir::{ApplicationNeeds, CrateGraph, StorageKind},
};

/// Validates that every storage entity referenced by a use case is declared in the infrastructure.
pub fn validate_applications(graph: &CrateGraph) -> Result<(), Vec<ValidationError>> {
    let defined_storages: HashSet<&str> = graph
        .infrastructures
        .iter()
        .flat_map(|infra| infra.storages.iter())
        .flat_map(|storage| match storage {
            StorageKind::Psql(psql) => psql
                .entities
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>(),
        })
        .collect();

    let mut errors = Vec::new();

    for app in &graph.applications {
        for uc in &app.use_cases {
            for need in &uc.needs {
                if let ApplicationNeeds::Storage(entity) = need
                    && !defined_storages.contains(entity.as_str())
                {
                    errors.push(ValidationError::MissingStorage {
                        use_case: uc.name.clone(),
                        entity: entity.clone(),
                    });
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
