use thiserror::Error;

/// Errors produced when parsing a JSON configuration.
#[derive(Debug, Error)]
pub enum ParseError {
    #[error("missing field '{field}' at '{path}'")]
    MissingField { path: String, field: String },
    #[error("invalid type at '{path}': expected {expected}, got {got}")]
    InvalidType {
        path: String,
        expected: &'static str,
        got: &'static str,
    },
    #[error("invalid value at '{path}': '{value}' — {reason}")]
    InvalidValue {
        path: String,
        value: String,
        reason: String,
    },
    #[error("unknown variant at '{path}': '{value}', expected one of {}", .expected.join(", "))]
    UnknownVariant {
        path: String,
        value: String,
        expected: Vec<&'static str>,
    },
}

impl ParseError {
    pub fn missing(path: impl Into<String>, field: impl Into<String>) -> Self {
        Self::MissingField {
            path: path.into(),
            field: field.into(),
        }
    }

    pub fn invalid_type(
        path: impl Into<String>,
        expected: &'static str,
        got: &'static str,
    ) -> Self {
        Self::InvalidType {
            path: path.into(),
            expected,
            got,
        }
    }

    pub fn invalid_value(
        path: impl Into<String>,
        value: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self::InvalidValue {
            path: path.into(),
            value: value.into(),
            reason: reason.into(),
        }
    }

    pub fn unknown_variant(
        path: impl Into<String>,
        value: impl Into<String>,
        expected: &[&'static str],
    ) -> Self {
        Self::UnknownVariant {
            path: path.into(),
            value: value.into(),
            expected: expected.to_vec(),
        }
    }
}
