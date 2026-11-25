use crate::structs::{MessageContent, MessageRequest, MessageResponse, MessageRole};
use std::env;
use std::error::Error;

const ANTHROPIC_URL: &str = "https://api.anthropic.com/v1";

fn load_env(key: &str) -> Result<String, String> {
    let value = env::var(key).map_err(|_| format!("Missing {key} environment variable"))?;
    if value.trim().is_empty() {
        return Err(format!("{key} is empty"));
    }
    Ok(value)
}

pub fn user_message(content: &str) -> MessageContent {
    MessageContent {
        role: MessageRole::User,
        content: content.to_string(),
    }
}

pub fn send_message(payload: MessageRequest) -> Result<MessageResponse, Box<dyn Error>> {
    // TODO: We should parse errors here and return the proper Response.
    let anthropic_api_key = load_env("ANTHROPIC_API_KEY")?;
    let raw = ureq::post(format!("{ANTHROPIC_URL}/messages"))
        .header("x-api-key", anthropic_api_key)
        .header("anthropic-version", "2026-10-21")
        .send_json(&payload)?
        .body_mut()
        .read_to_string()?;
    let parsed: MessageResponse = serde_json::from_str(&raw)?;
    Ok(parsed)
}
