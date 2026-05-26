use std::collections::HashSet;

use crate::{
    error::ValidationError,
    ir::{ApplicationNeeds, CrateGraph},
};

/// Validates cross-layer constraints, such as permission targets existing in the domain.
pub fn validate_cross_layer(graph: &CrateGraph) -> Result<(), Vec<ValidationError>> {
    let defined_targets: HashSet<&str> = graph
        .domains
        .iter()
        .filter_map(|d| d.permissions.as_ref())
        .flat_map(|p| p.targets.iter().map(|t| t.as_str()))
        .collect();

    let mut errors = Vec::new();

    for app in &graph.applications {
        for uc in &app.use_cases {
            for need in &uc.needs {
                if let ApplicationNeeds::Permission(perm) = need
                    && !defined_targets.is_empty()
                    && !defined_targets.contains(perm.target.as_str())
                {
                    errors.push(ValidationError::MissingPermissionTarget {
                        use_case: uc.name.clone(),
                        target: perm.target.clone(),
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
