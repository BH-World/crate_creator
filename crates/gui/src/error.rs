use thiserror::Error;

#[derive(Debug, Error)]
pub enum GuiError {
    #[error("no graph loaded")]
    NoGraph,
    #[error("state lock poisoned")]
    LockPoisoned,
    #[error("serialization error: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("core error: {0}")]
    Core(#[from] cc_core::error::CoreError),
}

impl serde::Serialize for GuiError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
