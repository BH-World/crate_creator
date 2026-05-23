use reqwest::blocking::Client;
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

#[derive(Deserialize, Debug)]
struct ContentBlock {
    #[serde(rename = "type")]
    block_type: String,
    text: Option<String>,
}

#[derive(Deserialize, Debug)]
struct ClaudeResponse {
    content: Vec<ContentBlock>,
    usage: Usage,
}

#[derive(Deserialize, Debug)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
}

fn anthropic_model() -> String {
    env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-sonnet-4-20250514".to_string())
}

fn strip_code_fences(content: &str) -> String {
    let trimmed = content.trim();
    if !trimmed.starts_with("```") {
        return trimmed.to_string();
    }

    let mut lines = trimmed.lines();
    let _ = lines.next();
    let body = lines
        .take_while(|line| !line.trim_start().starts_with("```"))
        .collect::<Vec<_>>()
        .join("\n");
    body.trim().to_string()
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

pub fn generate_logic(prompt: &str) -> Result<String, String> {
    println!(
        "\n===== Claude prompt start =====\n{}\n===== Claude prompt end =====\n",
        prompt
    );

    // let api_key = env::var("ANTHROPIC_API_KEY").map_err(|_| {
    //     "ANTHROPIC_API_KEY is required when a use case defines an 'ia' field".to_string()
    // })?;

    // let client = Client::builder()
    //     .timeout(Duration::from_secs(60))
    //     .build()
    //     .map_err(|e| format!("Failed to build Claude HTTP client: {}", e))?;

    // let response = client
    //     .post("https://api.anthropic.com/v1/messages")
    //     .header("x-api-key", api_key)
    //     .header("anthropic-version", "2023-06-01")
    //     .header("content-type", "application/json")
    //     .json(&ClaudeRequest {
    //         model: anthropic_model(),
    //         max_tokens: 1400,
    //         messages: vec![Message {
    //             role: "user".to_string(),
    //             content: prompt.to_string(),
    //         }],
    //     })
    //     .send()
    //     .map_err(|e| format!("Claude API request failed: {}", e))?;

    // if !response.status().is_success() {
    //     let status = response.status();
    //     let body = response.text().unwrap_or_default();
    //     return Err(format!("Claude API error {}: {}", status, body));
    // }

    // let response: ClaudeResponse = response
    //     .json()
    //     .map_err(|e| format!("Failed to decode Claude response: {}", e))?;

    // let text = response
    //     .content
    //     .iter()
    //     .filter(|block| block.block_type == "text")
    //     .filter_map(|block| block.text.as_deref())
    //     .collect::<Vec<_>>()
    //     .join("\n")
    //     .trim()
    //     .to_string();

    // if text.is_empty() {
    //     return Err("Claude returned an empty response".to_string());
    // }

    // println!(
    //     "\n===== Claude response start =====\n{}\n===== Claude response end =====\n",
    //     text
    // );
    // println!(
    //     "[Claude usage] input={} output={}",
    //     response.usage.input_tokens, response.usage.output_tokens
    // );

    // Ok(extract_execute_body(&text))
    Ok(prompt.to_string())
}
