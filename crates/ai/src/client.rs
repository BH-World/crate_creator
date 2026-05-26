use crate::error::AiError;
use serde::{Deserialize, Serialize};
use std::{env, time::Duration};

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct ClaudeRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
}

#[derive(Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
}

#[derive(Deserialize)]
struct ClaudeResponse {
    content: Vec<ContentBlock>,
}

fn strip_code_fences(content: &str) -> String {
    let trimmed = content.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }
    let mut lines = trimmed.lines();
    let _ = lines.next();
    let body: Vec<&str> = lines
        .take_while(|l| !l.trim_start().starts_with("```"))
        .collect();
    body.join("\n").trim().to_string()
}

fn extract_execute_body(content: &str) -> String {
    let stripped = strip_code_fences(content);
    let trimmed = stripped.trim();
    if (trimmed.contains("fn execute") || trimmed.contains("async fn execute"))
        && let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}'))
        && start < end
    {
        return trimmed[start + 1..end].trim().to_string();
    }
    trimmed.to_string()
}

/// Blocking HTTP client for the Claude API.
pub struct AiClient {
    api_key: String,
    model: String,
    http: reqwest::blocking::Client,
}

impl AiClient {
    /// Creates a client from the `ANTHROPIC_API_KEY` environment variable.
    pub fn from_env() -> Result<Self, AiError> {
        let api_key = env::var("ANTHROPIC_API_KEY").map_err(|_| AiError::MissingApiKey)?;
        let model =
            env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-sonnet-4-20250514".to_string());
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()?;
        Ok(Self {
            api_key,
            model,
            http,
        })
    }

    /// Sends a prompt to Claude and returns the generated text.
    pub fn complete(&self, prompt: &str, max_tokens: u32) -> Result<String, AiError> {
        let response = self
            .http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&ClaudeRequest {
                model: self.model.clone(),
                max_tokens,
                messages: vec![Message {
                    role: "user".to_string(),
                    content: prompt.to_string(),
                }],
            })
            .send()?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            let body = response.text().unwrap_or_default();
            return Err(AiError::ApiError { status, body });
        }

        let decoded: ClaudeResponse = response.json()?;
        let text = decoded
            .content
            .iter()
            .filter(|b| b.block_type == "text")
            .filter_map(|b| b.text.as_deref())
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();

        if text.is_empty() {
            return Err(AiError::EmptyResponse);
        }
        Ok(extract_execute_body(&text))
    }
}
