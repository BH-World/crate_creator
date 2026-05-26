use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Validation errors:\n{}", format_validation_errors(.0))]
    Validation(Vec<ValidationError>),
    #[error("Generate error: {0}")]
    Generate(#[from] GenerateError),
}

fn format_validation_errors(errors: &[ValidationError]) -> String {
    errors
        .iter()
        .map(|e| format!("  - {}", e))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("adapter '{adapter}' references unknown use case '{name}'")]
    MissingUseCase { adapter: String, name: String },
    #[error("use case '{use_case}' references unknown storage entity '{entity}'")]
    MissingStorage { use_case: String, entity: String },
    #[error("use case '{use_case}' references unknown permission target '{target}'")]
    MissingPermissionTarget { use_case: String, target: String },
    #[error("use case '{use_case}' has unknown need kind '{kind}'")]
    UnknownNeedKind { use_case: String, kind: String },
    #[error("use case '{use_case}' has unknown return target '{target}'")]
    UnknownReturnTarget { use_case: String, target: String },
}

#[derive(Debug, Error)]
pub enum GenerateError {
    #[error("IO error writing '{path}': {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("template '{template}': {reason}")]
    Template { template: String, reason: String },
    #[error("format error: {0}")]
    Format(String),
}
