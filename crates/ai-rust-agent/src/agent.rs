//! Bounded model/tool orchestration loop.

use ai_rust_core::{AiError, GenerateRequest, Message, Model, Result, Usage};
use serde_json::Value;

use crate::Tool;

/// A model-driven agent with an explicit set of local tools.
#[derive(Clone)]
pub struct Agent {
    model: Model,
    tools: Vec<Tool>,
    max_iterations: u32,
}

impl std::fmt::Debug for Agent {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Agent")
            .field("model", &self.model)
            .field("tools", &self.tools)
            .field("max_iterations", &self.max_iterations)
            .finish()
    }
}

/// Builder for [`Agent`].
pub struct AgentBuilder {
    model: Model,
    tools: Vec<Tool>,
    max_iterations: u32,
}

impl Agent {
    /// Start building an agent around a configured model.
    pub fn builder(model: Model) -> AgentBuilder {
        AgentBuilder {
            model,
            tools: Vec::new(),
            max_iterations: 8,
        }
    }

    /// Run the agent until it produces a final assistant message or reaches
    /// the configured iteration limit.
    pub async fn run(&self, mut messages: Vec<Message>) -> Result<AgentResult> {
        if messages.is_empty() {
            return Err(AiError::InvalidRequest(
                "agent requires at least one input message".to_owned(),
            ));
        }

        let definitions = self
            .tools
            .iter()
            .map(|tool| tool.definition().clone())
            .collect::<Vec<_>>();
        let mut usage = Usage::default();

        for iteration in 0..self.max_iterations {
            let mut request = GenerateRequest::new(self.model.id(), messages.clone());
            request.tools = definitions.clone();
            let response = self.model.generate_request(request).await?;
            usage += response.usage;

            let assistant_message = response.message;
            let tool_calls = assistant_message.tool_calls.clone();
            messages.push(assistant_message.clone());

            if tool_calls.is_empty() {
                return Ok(AgentResult {
                    final_message: assistant_message,
                    messages,
                    usage,
                    iterations: iteration + 1,
                });
            }

            for call in tool_calls {
                let tool = self
                    .tools
                    .iter()
                    .find(|tool| tool.definition().name == call.name)
                    .ok_or_else(|| {
                        AiError::Tool(format!("model requested unregistered tool '{}'", call.name))
                    })?;

                let output: Value = tool.execute(call.arguments).await?;
                let content = serde_json::to_string(&output)?;
                messages.push(Message::tool(call.id, content));
            }
        }

        Err(AiError::MaxIterations(self.max_iterations))
    }
}

impl AgentBuilder {
    /// Register a tool available to the model.
    pub fn tool(mut self, tool: Tool) -> Self {
        self.tools.push(tool);
        self
    }

    /// Set the maximum number of model/tool rounds. Defaults to eight.
    pub fn max_iterations(mut self, max_iterations: u32) -> Self {
        self.max_iterations = max_iterations;
        self
    }

    /// Validate configuration and build the agent.
    pub fn build(self) -> Result<Agent> {
        if self.max_iterations == 0 {
            return Err(AiError::InvalidRequest(
                "max_iterations must be greater than zero".to_owned(),
            ));
        }

        for (index, tool) in self.tools.iter().enumerate() {
            if tool.definition().name.trim().is_empty() {
                return Err(AiError::InvalidRequest(
                    "tool names must not be empty".to_owned(),
                ));
            }
            if self.tools[..index]
                .iter()
                .any(|prior| prior.definition().name == tool.definition().name)
            {
                return Err(AiError::InvalidRequest(format!(
                    "duplicate tool name '{}'",
                    tool.definition().name
                )));
            }
        }

        Ok(Agent {
            model: self.model,
            tools: self.tools,
            max_iterations: self.max_iterations,
        })
    }
}

/// Final output and conversation state from a successful agent run.
#[derive(Clone, Debug)]
pub struct AgentResult {
    /// Final assistant response.
    pub final_message: Message,
    /// Full conversation including assistant tool calls and tool results.
    pub messages: Vec<Message>,
    /// Aggregated usage reported by each model iteration.
    pub usage: Usage,
    /// Number of model iterations performed.
    pub iterations: u32,
}

impl AgentResult {
    /// Return the final assistant text.
    pub fn text(&self) -> String {
        self.final_message.text()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use ai_rust_core::{
        AiError, AiStream, FinishReason, GenerateRequest, GenerateResponse, LanguageModel,
        Message, Model, Result, Role, ToolCall, Usage,
    };
    use serde_json::json;

    use crate::{Agent, Tool};

    struct MockModel {
        responses: Mutex<VecDeque<GenerateResponse>>,
    }

    #[async_trait]
    impl LanguageModel for MockModel {
        async fn generate(&self, _request: GenerateRequest) -> Result<GenerateResponse> {
            self.responses
                .lock()
                .map_err(|_| AiError::InvalidRequest("mock lock poisoned".to_owned()))?
                .pop_front()
                .ok_or_else(|| AiError::InvalidRequest("no mock response left".to_owned()))
        }

        async fn stream(&self, _request: GenerateRequest) -> Result<AiStream> {
            Err(AiError::InvalidRequest("stream not used by this test".to_owned()))
        }
    }

    fn response(message: Message, tokens: u64) -> GenerateResponse {
        GenerateResponse {
            message,
            finish_reason: Some(FinishReason::Stop),
            usage: Usage {
                prompt_tokens: tokens,
                completion_tokens: 1,
                total_tokens: tokens + 1,
            },
        }
    }

    #[tokio::test]
    async fn agent_executes_registered_tool_and_returns_final_message() {
        let first = Message {
            role: Role::Assistant,
            content: Vec::new(),
            tool_calls: vec![ToolCall {
                id: "call-1".to_owned(),
                name: "lookup".to_owned(),
                arguments: json!({"key": "rust"}),
            }],
            tool_call_id: None,
            name: None,
        };
        let second = Message::assistant("Rust is a systems programming language.");
        let mock = MockModel {
            responses: Mutex::new(VecDeque::from([
                response(first, 3),
                response(second, 4),
            ])),
        };
        let model = Model::new(Arc::new(mock), "mock-model");
        let tool = Tool::new(
            "lookup",
            "Look up a key",
            json!({"type": "object"}),
            |_input| async move { Ok(json!({"value": "Rust"})) },
        );
        let agent = Agent::builder(model).tool(tool).build().expect("agent builds");

        let result = agent.run(vec![Message::user("What is Rust?")]).await.expect("run succeeds");
        assert!(result.text().starts_with("Rust is a systems"));
        assert_eq!(result.iterations, 2);
        assert_eq!(result.messages.len(), 4);
        assert_eq!(result.usage.total_tokens, 9);
    }

    #[test]
    fn builder_rejects_zero_iterations() {
        let mock = MockModel {
            responses: Mutex::new(VecDeque::new()),
        };
        let model = Model::new(Arc::new(mock), "mock-model");
        let result = Agent::builder(model).max_iterations(0).build();
        assert!(matches!(result, Err(AiError::InvalidRequest(_))));
    }
}
