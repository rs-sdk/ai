//! OpenAI-compatible Chat Completions provider.
//!
//! The adapter uses bearer-token authentication and defaults to
//! `https://api.openai.com/v1`. Compatible endpoints can be configured with
//! [`OpenAiProvider::with_base_url`].

use async_stream::try_stream;
use async_trait::async_trait;
use futures_util::StreamExt;
use reqwest::{Client, Response, StatusCode};
use std::time::Duration;
use serde_json::{json, Value};

use ai_rust_core::{
    AiError, AiStream, ContentPart, FinishReason, GenerateRequest, GenerateResponse,
    LanguageModel, Message, Model, Result, Role, StreamEvent, Usage,
};

/// OpenAI-compatible provider configuration.
#[derive(Clone)]
pub struct OpenAiProvider {
    api_key: String,
    base_url: String,
    http: Client,
    timeout: Option<Duration>,
    include_stream_usage: bool,
}

impl std::fmt::Debug for OpenAiProvider {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OpenAiProvider")
            .field("base_url", &self.base_url)
            .field("api_key", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl OpenAiProvider {
    /// Create a provider using the official OpenAI API base URL.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            base_url: "https://api.openai.com/v1".to_owned(),
            http: Client::new(),
            timeout: None,
            include_stream_usage: false,
        }
    }

    /// Configure a compatible API base URL, including its version path (for example `/v1`).
    ///
    /// The `/chat/completions` resource path is appended by the adapter.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_owned();
        self
    }

    /// Supply a preconfigured Reqwest client.
    pub fn with_http_client(mut self, http: Client) -> Self {
        self.http = http;
        self
    }

    /// Configure a request timeout. The value applies to both generation and streaming.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Ask the provider to include a usage-only chunk in streaming responses.
    ///
    /// This is disabled by default because some OpenAI-compatible services do
    /// not accept the `stream_options` request field.
    pub fn with_stream_usage(mut self, enabled: bool) -> Self {
        self.include_stream_usage = enabled;
        self
    }

    /// Bind this provider to a model identifier.
    pub fn model(&self, model_id: impl Into<String>) -> Model {
        Model::new(std::sync::Arc::new(self.clone()), model_id)
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }

    async fn send(&self, request: &GenerateRequest, stream: bool) -> Result<Response> {
        if self.api_key.trim().is_empty() {
            return Err(AiError::InvalidRequest(
                "API key must not be empty".to_owned(),
            ));
        }
        if request.model.trim().is_empty() {
            return Err(AiError::InvalidRequest(
                "model identifier must not be empty".to_owned(),
            ));
        }

        let body = request_body(request, stream, self.include_stream_usage);
        let mut builder = self
            .http
            .post(self.endpoint())
            .bearer_auth(&self.api_key)
            .json(&body);
        if let Some(timeout) = self.timeout {
            builder = builder.timeout(timeout);
        }
        builder
            .send()
            .await
            .map_err(|error| AiError::Http(error.to_string()))
    }
}

#[async_trait]
impl LanguageModel for OpenAiProvider {
    async fn generate(&self, request: GenerateRequest) -> Result<GenerateResponse> {
        let response = self.send(&request, false).await?;
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|error| AiError::Http(error.to_string()))?;

        if !status.is_success() {
            return Err(provider_error(status, &body));
        }

        let value: Value = serde_json::from_str(&body)?;
        parse_completion(&value)
    }

    async fn stream(&self, request: GenerateRequest) -> Result<AiStream> {
        let response = self.send(&request, true).await?;
        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .map_err(|error| AiError::Http(error.to_string()))?;
            return Err(provider_error(status, &body));
        }

        let output = try_stream! {
            let mut source = response.bytes_stream();
            let mut buffer: Vec<u8> = Vec::new();
            let mut finished = false;

            while let Some(chunk) = source.next().await {
                let chunk = chunk.map_err(|error| AiError::Http(error.to_string()))?;
                buffer.extend_from_slice(&chunk);

                while let Some((frame_end, delimiter_len)) = find_sse_delimiter(&buffer) {
                    let frame = String::from_utf8_lossy(&buffer[..frame_end]).into_owned();
                    buffer.drain(..frame_end + delimiter_len);
                    if let Some(data) = extract_sse_data(&frame) {
                        if data == "[DONE]" {
                            if !finished {
                                yield StreamEvent::Finished { reason: None };
                                finished = true;
                            }
                            continue;
                        }
                        let payload: Value = serde_json::from_str(&data)?;
                        for event in parse_stream_payload(&payload) {
                            if matches!(&event, StreamEvent::Finished { .. }) {
                                finished = true;
                            }
                            yield event;
                        }
                    }
                }
            }

            if !buffer.is_empty() {
                let frame = String::from_utf8_lossy(&buffer).into_owned();
                if let Some(data) = extract_sse_data(&frame) {
                    if data != "[DONE]" {
                        let payload: Value = serde_json::from_str(&data)?;
                        for event in parse_stream_payload(&payload) {
                            if matches!(&event, StreamEvent::Finished { .. }) {
                                finished = true;
                            }
                            yield event;
                        }
                    }
                }
            }

            if !finished {
                yield StreamEvent::Finished { reason: None };
            }
        };

        Ok(Box::pin(output))
    }
}

fn request_body(request: &GenerateRequest, stream: bool, include_stream_usage: bool) -> Value {
    let mut body = json!({
        "model": request.model,
        "messages": request.messages.iter().map(message_to_wire).collect::<Vec<_>>(),
        "stream": stream,
    });

    if let Some(temperature) = request.temperature {
        body["temperature"] = json!(temperature);
    }
    if let Some(max_tokens) = request.max_tokens {
        body["max_tokens"] = json!(max_tokens);
    }
    if !request.tools.is_empty() {
        body["tools"] = Value::Array(
            request
                .tools
                .iter()
                .map(|tool| {
                    json!({
                        "type": "function",
                        "function": {
                            "name": tool.name,
                            "description": tool.description,
                            "parameters": tool.parameters,
                        }
                    })
                })
                .collect(),
        );
    }
    if let Some(format) = &request.response_format {
        body["response_format"] = match format {
            ai_rust_core::ResponseFormat::JsonObject => json!({ "type": "json_object" }),
            ai_rust_core::ResponseFormat::JsonSchema { name, schema, strict } => json!({
                "type": "json_schema",
                "json_schema": {
                    "name": name,
                    "schema": schema,
                    "strict": strict,
                }
            }),
        };
    }
    if stream && include_stream_usage {
        body["stream_options"] = json!({ "include_usage": true });
    }
    body
}

fn message_to_wire(message: &Message) -> Value {
    let role = match &message.role {
        Role::System => "system",
        Role::Developer => "developer",
        Role::User => "user",
        Role::Assistant => "assistant",
        Role::Tool => "tool",
    };

    let mut output = json!({ "role": role });
    if message.content.is_empty() {
        output["content"] = Value::Null;
    } else if message.content.iter().all(|part| matches!(part, ContentPart::Text { .. })) {
        output["content"] = Value::String(message.text());
    } else {
        output["content"] = Value::Array(
            message
                .content
                .iter()
                .map(|part| match part {
                    ContentPart::Text { text } => json!({ "type": "text", "text": text }),
                    ContentPart::ImageUrl { url, detail } => {
                        let mut image = json!({ "url": url });
                        if let Some(detail) = detail {
                            image["detail"] = json!(detail);
                        }
                        json!({ "type": "image_url", "image_url": image })
                    }
                })
                .collect(),
        );
    }

    if !message.tool_calls.is_empty() {
        output["tool_calls"] = Value::Array(
            message
                .tool_calls
                .iter()
                .map(|call| {
                    json!({
                        "id": call.id,
                        "type": "function",
                        "function": {
                            "name": call.name,
                            "arguments": call.arguments.to_string(),
                        }
                    })
                })
                .collect(),
        );
    }
    if let Some(call_id) = &message.tool_call_id {
        output["tool_call_id"] = json!(call_id);
    }
    if let Some(name) = &message.name {
        output["name"] = json!(name);
    }
    output
}

fn parse_completion(value: &Value) -> Result<GenerateResponse> {
    let message = value
        .pointer("/choices/0/message")
        .ok_or_else(|| {
            AiError::ProviderResponse(
                "response did not contain choices[0].message".to_owned(),
            )
        })?;

    let content = match message.get("content") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    };

    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for call in calls {
            let id = call.get("id").and_then(Value::as_str).unwrap_or_default();
            let function = call.get("function").unwrap_or(&Value::Null);
            let name = function
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let arguments = function
                .get("arguments")
                .and_then(Value::as_str)
                .unwrap_or("{}");
            let parsed = serde_json::from_str(arguments)
                .unwrap_or_else(|_| json!({ "_raw": arguments }));
            tool_calls.push(ai_rust_core::ToolCall {
                id: id.to_owned(),
                name: name.to_owned(),
                arguments: parsed,
            });
        }
    }

    let finish_reason = value
        .pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
        .map(parse_finish_reason);
    let usage = value.get("usage").map(parse_usage).unwrap_or_default();

    Ok(GenerateResponse {
        message: Message {
            role: Role::Assistant,
            content: if content.is_empty() {
                Vec::new()
            } else {
                vec![ContentPart::text(content)]
            },
            tool_calls,
            tool_call_id: None,
            name: None,
        },
        finish_reason,
        usage,
    })
}

fn parse_stream_payload(payload: &Value) -> Vec<StreamEvent> {
    let mut events = Vec::new();

    if let Some(usage) = payload.get("usage") {
        events.push(StreamEvent::Usage {
            usage: parse_usage(usage),
        });
    }

    if let Some(choice) = payload.pointer("/choices/0") {
        if let Some(delta) = choice.get("delta") {
            if let Some(text) = delta.get("content").and_then(Value::as_str) {
                if !text.is_empty() {
                    events.push(StreamEvent::TextDelta {
                        text: text.to_owned(),
                    });
                }
            }
            if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
                for call in calls {
                    let raw_index = call
                        .get("index")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    let index = u32::try_from(raw_index).unwrap_or(u32::MAX);
                    let id = call.get("id").and_then(Value::as_str).map(str::to_owned);
                    let function = call.get("function");
                    let name = function
                        .and_then(|value| value.get("name"))
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let arguments = function
                        .and_then(|value| value.get("arguments"))
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    events.push(StreamEvent::ToolCallDelta {
                        index,
                        id,
                        name,
                        arguments,
                    });
                }
            }
        }

        if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
            events.push(StreamEvent::Finished {
                reason: Some(parse_finish_reason(reason)),
            });
        }
    }

    events
}

fn parse_usage(value: &Value) -> Usage {
    Usage {
        prompt_tokens: value
            .get("prompt_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        completion_tokens: value
            .get("completion_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        total_tokens: value
            .get("total_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    }
}

fn parse_finish_reason(reason: &str) -> FinishReason {
    match reason {
        "stop" => FinishReason::Stop,
        "length" => FinishReason::Length,
        "tool_calls" | "function_call" => FinishReason::ToolCalls,
        "content_filter" => FinishReason::ContentFilter,
        other => FinishReason::Other(other.to_owned()),
    }
}

fn provider_error(status: StatusCode, body: &str) -> AiError {
    let parsed: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let message = parsed
        .pointer("/error/message")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| truncate(body, 2_000));
    AiError::Provider {
        status: status.as_u16(),
        message,
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let mut output: String = text.chars().take(max_chars).collect();
    output.push_str("…");
    output
}

fn find_sse_delimiter(buffer: &[u8]) -> Option<(usize, usize)> {
    if buffer.len() >= 4 {
        for index in 0..=buffer.len() - 4 {
            if &buffer[index..index + 4] == b"\r\n\r\n" {
                return Some((index, 4));
            }
        }
    }
    if buffer.len() >= 2 {
        for index in 0..=buffer.len() - 2 {
            if &buffer[index..index + 2] == b"\n\n" {
                return Some((index, 2));
            }
        }
    }
    None
}

fn extract_sse_data(frame: &str) -> Option<String> {
    let lines: Vec<&str> = frame
        .lines()
        .filter_map(|line| line.strip_prefix("data:"))
        .map(str::trim_start)
        .collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        extract_sse_data, find_sse_delimiter, parse_completion, parse_stream_payload, request_body,
    };
    use ai_rust_core::{GenerateRequest, Message, StreamEvent};
    use serde_json::json;

    #[test]
    fn parses_normal_completion() {
        let response = json!({
            "choices": [{
                "message": {"role": "assistant", "content": "hello", "tool_calls": []},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 3, "completion_tokens": 2, "total_tokens": 5}
        });

        let parsed = parse_completion(&response).expect("fixture should parse");
        assert_eq!(parsed.message.text(), "hello");
        assert_eq!(parsed.usage.total_tokens, 5);
    }

    #[test]
    fn serializes_tool_definitions_and_stream_flag() {
        let mut request = GenerateRequest::new("example-model", vec![Message::user("hi")]);
        request.tools.push(ai_rust_core::ToolDefinition {
            name: "lookup".to_owned(),
            description: "Find an item".to_owned(),
            parameters: json!({"type": "object"}),
        });
        let body = request_body(&request, true, false);
        assert_eq!(body["stream"], true);
        assert_eq!(body["tools"][0]["function"]["name"], "lookup");
        assert!(body.get("stream_options").is_none());

        let body_with_usage = request_body(&request, true, true);
        assert_eq!(body_with_usage["stream_options"]["include_usage"], true);
    }

    #[test]
    fn handles_crlf_sse_frames() {
        let bytes = b"data: {\"choices\":[]}\r\n\r\n";
        let (end, delimiter_len) = find_sse_delimiter(bytes).expect("delimiter expected");
        let frame = String::from_utf8_lossy(&bytes[..end]);
        assert_eq!(delimiter_len, 4);
        assert_eq!(extract_sse_data(&frame).as_deref(), Some("{\"choices\":[]}"));
    }

    #[test]
    fn parses_text_stream_delta() {
        let payload = json!({"choices": [{"delta": {"content": "hello"}}]});
        let events = parse_stream_payload(&payload);
        assert!(matches!(&events[0], StreamEvent::TextDelta { text } if text == "hello"));
    }
}
