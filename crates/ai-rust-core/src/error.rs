//! Shared error types.

/// Result type used throughout the SDK.
pub type Result<T> = std::result::Result<T, AiError>;

/// Errors returned by the core SDK and provider adapters.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AiError {
    /// The request is invalid before it reaches a provider.
    #[error("invalid request: {0}")]
    InvalidRequest(String),

    /// An HTTP transport operation failed.
    #[error("HTTP transport error: {0}")]
    Http(String),

    /// A provider returned a non-success HTTP status.
    #[error("provider returned HTTP {status}: {message}")]
    Provider { status: u16, message: String },

    /// A provider returned a successful response that did not match the expected protocol.
    #[error("invalid provider response: {0}")]
    ProviderResponse(String),

    /// JSON encoding or decoding failed.
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    /// A registered tool failed during execution or a requested tool was missing.
    #[error("tool error: {0}")]
    Tool(String),

    /// The agent reached its configured iteration limit without a final answer.
    #[error("agent reached its maximum iteration count ({0})")]
    MaxIterations(u32),
}
