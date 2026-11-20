use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnthropicModel {
    #[serde(rename = "claude-sonnet-5-5")]
    Sonnet,
    #[serde(rename = "claude-haiku-5-5")]
    Haiku,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseType {
    Message,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    Text,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageRole {
    User,
    Assistant,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageStopReason {
    EndTurn,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MessageRequest {
    pub model: AnthropicModel,
    pub max_tokens: u32,
    pub messages: Vec<MessageContent>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MessageResponse {
    pub id: String,
    pub r#type: ResponseType,
    pub role: MessageRole,
    pub model: AnthropicModel,
    pub stop_reason: MessageStopReason,
    pub content: Vec<MessageResponseContent>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MessageResponseContent {
    pub r#type: ContentType,
    pub text: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MessageContent {
    pub role: MessageRole,
    pub content: String,
}
