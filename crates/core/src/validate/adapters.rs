use std::collections::HashSet;

use crate::{
    error::ValidationError,
    ir::{AdapterType, CrateGraph, HttpRouteNeed},
};

/// Validates that every use case referenced by an HTTP route is declared in the graph.
pub fn validate_adapters(graph: &CrateGraph) -> Result<(), Vec<ValidationError>> {
    let defined: HashSet<&str> = graph
        .applications
        .iter()
        .flat_map(|app| app.use_cases.iter())
        .map(|uc| uc.name.as_str())
        .collect();

    let mut errors = Vec::new();

    for adapter in &graph.adapters {
        let AdapterType::Http(config) = &adapter.adapter_type;
        for route in &config.routes {
            for need in &route.needs {
                if let HttpRouteNeed::UseCase(call) = need
                    && !defined.contains(call.name.as_str())
                {
                    errors.push(ValidationError::MissingUseCase {
                        adapter: route.name.clone(),
                        name: call.name.clone(),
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
