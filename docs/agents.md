# Agents and tools

## Tool contract

A tool consists of a name, description, JSON Schema input definition, and an async handler accepting a `serde_json::Value`. The schema is sent to the model; the handler remains local to the application.

Handlers should validate their inputs even when a JSON Schema is provided. The schema guides the model but is not an authorization boundary.

## Execution model

The first agent implementation processes tool calls sequentially. Each call must match a registered tool. The output is serialized into a tool result message and appended to the conversation before the next model iteration.

`max_iterations` limits model/tool rounds. If the limit is reached without a final assistant response, `AiError::MaxIterations` is returned.

## Safety guidance

- Never register a privileged tool unless the calling user is authorized to use it.
- Apply argument validation and authorization inside handlers.
- Use narrow, least-privilege tools instead of generic shell or filesystem access.
- Add an application-level approval step for external side effects until the SDK includes a first-class approval API.
- Treat tool output as untrusted data when it is passed back to a model.

Approval, timeout, parallel execution, subagents, persistence, and durable resume are planned but not implemented in this release.

## Typed handlers

Use `Tool::typed::<Input, _, _>(...)` when you want Serde to decode arguments into a Rust struct before invoking the handler. Invalid JSON or missing fields become a tool error and the handler is not called. You still need to provide the model-facing JSON Schema and enforce application authorization inside the handler.
