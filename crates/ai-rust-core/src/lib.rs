//! Provider-neutral foundations for the `ai-rust` SDK.
//!
//! This crate defines the common message, request, response, stream, error,
//! and model interfaces shared by provider adapters and orchestration layers.

mod error;
mod message;
mod model;
mod request;
mod response;

pub use error::{AiError, Result};
pub use message::{ContentPart, Message, Role, ToolCall, ToolDefinition};
pub use model::{AiStream, LanguageModel, Model};
pub use request::{GenerateRequest, ResponseFormat};
pub use response::{FinishReason, GenerateResponse, StreamEvent, Usage};
