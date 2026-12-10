//! Provider model trait and ergonomic model handle.

use std::pin::Pin;
use std::sync::Arc;

use async_trait::async_trait;
use futures_core::Stream;

use crate::{AiError, GenerateRequest, GenerateResponse, Message, Result, StreamEvent};

/// Stream of normalized model events.
pub type AiStream = Pin<Box<dyn Stream<Item = Result<StreamEvent>> + Send + 'static>>;

/// Provider adapter contract implemented by concrete model providers.
#[async_trait]
pub trait LanguageModel: Send + Sync {
    /// Execute a complete generation request.
    async fn generate(&self, request: GenerateRequest) -> Result<GenerateResponse>;

    /// Start a streaming generation request.
    async fn stream(&self, request: GenerateRequest) -> Result<AiStream>;
}

/// A model identifier bound to a provider implementation.
#[derive(Clone)]
pub struct Model {
    provider: Arc<dyn LanguageModel>,
    model_id: String,
}

impl std::fmt::Debug for Model {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Model")
            .field("model_id", &self.model_id)
            .finish_non_exhaustive()
    }
}

impl Model {
    /// Bind a provider implementation to a model identifier.
    pub fn new(provider: Arc<dyn LanguageModel>, model_id: impl Into<String>) -> Self {
        Self {
            provider,
            model_id: model_id.into(),
        }
    }

    /// Return the configured model identifier.
    pub fn id(&self) -> &str {
        &self.model_id
    }

    /// Generate a response for the given conversation.
    pub async fn generate(&self, messages: Vec<Message>) -> Result<GenerateResponse> {
        self.generate_request(GenerateRequest::new(self.model_id.clone(), messages))
            .await
    }

    /// Generate a response from a plain text prompt.
    pub async fn generate_text(&self, prompt: impl Into<String>) -> Result<GenerateResponse> {
        self.generate(vec![Message::user(prompt)]).await
    }

    /// Generate a response using a fully configured request.
    pub async fn generate_request(&self, mut request: GenerateRequest) -> Result<GenerateResponse> {
        if request.messages.is_empty() {
            return Err(AiError::InvalidRequest(
                "at least one conversation message is required".to_owned(),
            ));
        }
        request.model = self.model_id.clone();
        self.provider.generate(request).await
    }

    /// Start a stream for the given conversation.
    pub async fn stream(&self, messages: Vec<Message>) -> Result<AiStream> {
        self.stream_request(GenerateRequest::new(self.model_id.clone(), messages))
            .await
    }

    /// Start a stream using a fully configured request.
    pub async fn stream_request(&self, mut request: GenerateRequest) -> Result<AiStream> {
        if request.messages.is_empty() {
            return Err(AiError::InvalidRequest(
                "at least one conversation message is required".to_owned(),
            ));
        }
        request.model = self.model_id.clone();
        self.provider.stream(request).await
    }
}
