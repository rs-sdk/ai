//! Async tool abstraction.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde::de::DeserializeOwned;
use serde_json::Value;

use ai_rust_core::{AiError, Result, ToolDefinition};

type ToolFuture = Pin<Box<dyn Future<Output = Result<Value>> + Send + 'static>>;
type ToolHandler = dyn Fn(Value) -> ToolFuture + Send + Sync + 'static;

/// A named tool with a JSON Schema input definition and async handler.
#[derive(Clone)]
pub struct Tool {
    definition: ToolDefinition,
    handler: Arc<ToolHandler>,
}

impl std::fmt::Debug for Tool {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tool")
            .field("definition", &self.definition)
            .finish_non_exhaustive()
    }
}

impl Tool {
    /// Create an asynchronous tool.
    ///
    /// The schema is sent to the model but is not a validation or authorization
    /// boundary. Validate input again inside the handler.
    pub fn new<F, Fut>(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: Value,
        handler: F,
    ) -> Self
    where
        F: Fn(Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value>> + Send + 'static,
    {
        let boxed_handler: Arc<ToolHandler> = Arc::new(move |input| {
            let future: ToolFuture = Box::pin(handler(input));
            future
        });

        Self {
            definition: ToolDefinition {
                name: name.into(),
                description: description.into(),
                parameters,
            },
            handler: boxed_handler,
        }
    }

    /// Create a tool whose input is deserialized into a Rust type before the handler runs.
    ///
    /// `T` must implement [`serde::Deserialize`]. A malformed input is returned as
    /// [`AiError::Tool`] and the handler is not called.
    pub fn typed<T, F, Fut>(
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: Value,
        handler: F,
    ) -> Self
    where
        T: DeserializeOwned + Send + 'static,
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value>> + Send + 'static,
    {
        let tool_name = name.into();
        let error_name = tool_name.clone();
        let handler = Arc::new(handler);

        Self::new(tool_name, description, parameters, move |input| {
            let handler = Arc::clone(&handler);
            let error_name = error_name.clone();
            async move {
                let input = serde_json::from_value::<T>(input).map_err(|error| {
                    AiError::Tool(format!(
                        "invalid input for tool '{}': {error}",
                        error_name
                    ))
                })?;
                (handler)(input).await
            }
        })
    }

    /// Return the model-facing tool definition.
    pub fn definition(&self) -> &ToolDefinition {
        &self.definition
    }

    /// Execute this tool handler.
    pub async fn execute(&self, input: Value) -> Result<Value> {
        if !input.is_object() {
            return Err(AiError::Tool(format!(
                "tool '{}' expected an object input",
                self.definition.name
            )));
        }
        (self.handler)(input).await
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::Tool;

    #[derive(Deserialize)]
    struct LookupInput {
        key: String,
    }

    #[tokio::test]
    async fn typed_tool_deserializes_arguments_before_execution() {
        let tool = Tool::typed::<LookupInput, _, _>(
            "lookup",
            "Look up a key",
            json!({"type": "object", "required": ["key"]}),
            |input| async move { Ok(json!({"found": input.key})) },
        );

        let result = tool.execute(json!({"key": "rust"})).await.expect("tool executes");
        assert_eq!(result["found"], "rust");
    }

    #[tokio::test]
    async fn typed_tool_rejects_invalid_arguments() {
        let tool = Tool::typed::<LookupInput, _, _>(
            "lookup",
            "Look up a key",
            json!({"type": "object", "required": ["key"]}),
            |input| async move { Ok(json!({"found": input.key})) },
        );

        let result = tool.execute(json!({})).await;
        assert!(matches!(result, Err(ai_rust_core::AiError::Tool(_))));
    }
}
