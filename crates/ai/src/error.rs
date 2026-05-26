use thiserror::Error;

/// Errors produced by the AI client.
#[derive(Debug, Error)]
pub enum AiError {
    #[error("ANTHROPIC_API_KEY environment variable is not set")]
    MissingApiKey,
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Claude API returned status {status}: {body}")]
    ApiError { status: u16, body: String },
    #[error("Claude returned an empty response")]
    EmptyResponse,
}
