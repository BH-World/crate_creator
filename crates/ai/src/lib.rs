pub mod client;
pub mod error;
pub mod prompts;

use cc_core::{
    error::{CoreError, GenerateError},
    generate::context::LogicGenerator,
};
use client::AiClient;
use error::AiError;

impl LogicGenerator for AiClient {
    fn generate_logic(&self, prompt: &str) -> Result<String, CoreError> {
        println!(
            "\n===== Claude prompt start =====\n{}\n===== Claude prompt end =====\n",
            prompt
        );
        self.complete(prompt, 1400).map_err(|e| {
            CoreError::Generate(GenerateError::Template {
                template: "ai_logic".to_string(),
                reason: e.to_string(),
            })
        })
    }
}

/// Creates an `AiClient` from the environment or returns an error.
pub fn ai_client_from_env() -> Result<AiClient, AiError> {
    AiClient::from_env()
}
