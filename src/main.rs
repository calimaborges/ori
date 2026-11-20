mod structs;

use std::env;
use structs::{AnthropicModel, MessageContent, MessageRequest, MessageResponse, MessageRole};

fn load_env(key: &str) -> Result<String, String> {
    let value = env::var(key).map_err(|_| format!("Missing {key} environment variable"))?;
    if value.trim().is_empty() {
        return Err(format!("{key} is empty"));
    }
    Ok(value)
}

fn main() -> Result<(), String> {
    let anthropic_api_key = load_env("ANTHROPIC_API_KEY")?;
    let url = "https://api.anthropic.com/v1/messages";
    let payload = MessageRequest {
        model: AnthropicModel::Haiku,
        max_tokens: 1024,
        messages: vec![MessageContent {
            role: MessageRole::User,
            content: "Hello, Claude".to_string(),
        }],
    };
    let raw = ureq::post(url)
        .header("x-api-key", anthropic_api_key)
        .header("anthropic-version", "2026-10-21")
        .send_json(&payload)
        .map_err(|e| format!("Request to {url} failed: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Failed to fetch {url}: {e}"))?;
    println!("{}", raw);
    let parsed: MessageResponse =
        serde_json::from_str(&raw).map_err(|e| format!("Failed to parse response: {e}"))?;

    println!("{:?}", parsed);
    Ok(())
}
