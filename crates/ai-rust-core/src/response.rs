//! Normalized model response and stream event types.

use serde::{Deserialize, Serialize};

use crate::{Message, ToolCall};

/// Token usage reported by a provider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Number of input/prompt tokens.
    #[serde(default)]
    pub prompt_tokens: u64,
    /// Number of generated/completion tokens.
    #[serde(default)]
    pub completion_tokens: u64,
    /// Total token count.
    #[serde(default)]
    pub total_tokens: u64,
}

impl std::ops::AddAssign for Usage {
    fn add_assign(&mut self, rhs: Self) {
        self.prompt_tokens = self.prompt_tokens.saturating_add(rhs.prompt_tokens);
        self.completion_tokens = self.completion_tokens.saturating_add(rhs.completion_tokens);
        self.total_tokens = self.total_tokens.saturating_add(rhs.total_tokens);
    }
}

/// Normalized reason a model stopped generating.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    Other(String),
}

/// Complete normalized response from a model.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenerateResponse {
    /// Assistant response message.
    pub message: Message,
    /// Normalized finish reason, if supplied by the provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<FinishReason>,
    /// Token usage reported by the provider.
    #[serde(default)]
    pub usage: Usage,
}

/// Normalized incremental event from a model stream.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum StreamEvent {
    /// Incremental assistant text.
    TextDelta { text: String },
    /// Partial tool-call information. Accumulate fragments by `index`.
    ToolCallDelta {
        index: u32,
        id: Option<String>,
        name: Option<String>,
        arguments: Option<String>,
    },
    /// Usage data, when the provider emits it.
    Usage { usage: Usage },
    /// Terminal stream event.
    Finished { reason: Option<FinishReason> },
}

impl StreamEvent {
    /// Convenience constructor for a complete tool call delta.
    pub fn tool_call(index: u32, call: &ToolCall) -> Self {
        Self::ToolCallDelta {
            index,
            id: Some(call.id.clone()),
            name: Some(call.name.clone()),
            arguments: Some(call.arguments.to_string()),
        }
    }
}
