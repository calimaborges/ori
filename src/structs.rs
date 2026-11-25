use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
pub enum MessageRole {
    User,
    Assistant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageStopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Refusal,
    ModelContextWindowExceeded,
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
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MessageResponseContent {
    Text { text: String },
    Thinking { thinking: String, signature: String },
    RedactedThinking { data: String },
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MessageContent {
    pub role: MessageRole,
    pub content: String,
}

impl From<&StoredMessage> for MessageContent {
    fn from(msg: &StoredMessage) -> Self {
        match msg {
            StoredMessage::User { content, .. } => MessageContent {
                role: MessageRole::User,
                content: content.to_string(),
            },
            StoredMessage::Assistant { content, .. } => MessageContent {
                role: MessageRole::Assistant,
                content: content.to_string(),
            },
        }
    }
}

impl From<&MessageContent> for StoredMessage {
    fn from(msg: &MessageContent) -> Self {
        StoredMessage::User {
            created_at: OffsetDateTime::now_utc(),
            content: msg.content.clone(),
        }
    }
}

impl From<&MessageResponse> for StoredMessage {
    fn from(res: &MessageResponse) -> Self {
        let mut text = String::new();
        let mut thinking = None;
        for block in &res.content {
            match block {
                MessageResponseContent::Text { text: t } => {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(t);
                }
                MessageResponseContent::Thinking { thinking: t, .. } => {
                    if !t.is_empty() {
                        thinking = Some(t.clone());
                    }
                }
                MessageResponseContent::RedactedThinking { .. } => {}
            }
        }
        StoredMessage::Assistant {
            created_at: OffsetDateTime::now_utc(),
            id: res.id.clone(),
            model: res.model,
            stop_reason: res.stop_reason,
            content: text,
            thinking,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StoredMessage {
    User {
        #[serde(with = "time::serde::rfc3339")]
        created_at: OffsetDateTime,
        content: String,
    },
    Assistant {
        #[serde(with = "time::serde::rfc3339")]
        created_at: OffsetDateTime,
        id: String,
        model: AnthropicModel,
        stop_reason: MessageStopReason,
        content: String,
        thinking: Option<String>,
    },
}
