# Architecture

## Overview

The workspace is divided into three layers:

1. **Core protocol (`ai-rust-core`)** — provider-neutral messages, requests, responses, events, errors, and the `LanguageModel` contract.
2. **Provider adapters (`ai-rust-provider-*`)** — network transport, authentication, wire serialization, provider errors, and response normalization.
3. **Orchestration (`ai-rust-agent`)** — tool registration, tool execution, and the model/tool loop.

The `ai-rust` crate is a convenience facade. Applications that need a smaller dependency graph can depend on individual crates.

## Dependency rules

- Core must not depend on provider crates or HTTP clients.
- Provider crates may depend on core and their own transport dependencies.
- Agent orchestration depends on core, not on a specific provider.
- The facade re-exports selected APIs and controls optional features.
- No crate may depend on the facade.

## Model contract

`LanguageModel` accepts a normalized `GenerateRequest` and returns either a normalized `GenerateResponse` or an `AiStream`. `Model` binds a provider implementation to a model identifier and fills that identifier into requests.

A provider adapter may preserve provider-specific raw response metadata, but common fields should map to stable core types. Unsupported provider features must be documented rather than silently emulated.

## Agent loop

The initial loop is intentionally small:

1. Send the current message history and registered tool definitions to the model.
2. Append the assistant response to history.
3. Return when the assistant response contains no tool calls.
4. Resolve each tool call against the registered tools.
5. Execute the handler and append a tool result message.
6. Repeat until a final answer or the configured iteration limit.

Tool handlers run sequentially in this version. A missing tool is an error. The SDK does not implicitly execute shell commands, network requests, or other capabilities.

## Error model

`AiError` distinguishes invalid requests, HTTP transport failures, provider HTTP errors, JSON serialization failures, tool failures, and iteration-limit exhaustion. Provider adapters should avoid returning secrets in error messages.

## Compatibility policy

The API is experimental until `1.0.0`. Additive changes are preferred, but breaking changes may occur during `0.x`. Public enums may be marked non-exhaustive as the event model evolves.
