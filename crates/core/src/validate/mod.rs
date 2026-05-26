pub mod adapters;
pub mod applications;
pub mod cross_layer;

use crate::{
    error::{CoreError, ValidationError},
    ir::CrateGraph,
};

/// Validates the complete crate graph, collecting all errors across all layers.
pub fn validate(graph: &CrateGraph) -> Result<(), CoreError> {
    let mut all_errors: Vec<ValidationError> = Vec::new();

    if let Err(errs) = adapters::validate_adapters(graph) {
        all_errors.extend(errs);
    }
    if let Err(errs) = applications::validate_applications(graph) {
        all_errors.extend(errs);
    }
    if let Err(errs) = cross_layer::validate_cross_layer(graph) {
        all_errors.extend(errs);
    }

    if all_errors.is_empty() {
        Ok(())
    } else {
        Err(CoreError::Validation(all_errors))
    }
}
