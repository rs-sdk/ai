# Roadmap

This roadmap describes intended scope, not a promise that every item is implemented. Completion requires code, tests, documentation, and a passing CI run.

## Phase 0 — Product and architecture

- [x] Define SDK goals and non-goals.
- [x] Define core/provider/agent boundaries.
- [x] Establish early-development compatibility policy.
- [ ] Publish ADRs for model identity, provider capabilities, error semantics, and versioning.

## Phase 1 — Workspace foundation

- [x] Set up Cargo workspace and crate metadata.
- [x] Add CI, formatting, linting, and documentation checks.
- [x] Add contribution, security, and agent instructions.
- [ ] Add release automation after crates.io ownership and package metadata are confirmed.

## Phase 2 — Core protocol

- [x] Define roles, content parts, messages, tool calls, and tool definitions.
- [x] Define generation request/response, usage, finish reasons, and stream events.
- [x] Define provider trait and model handle.
- [ ] Add richer metadata and provider capability negotiation.

## Phase 3 — HTTP transport

- [x] Implement HTTP transport in the OpenAI adapter.
- [x] Handle non-success status codes and JSON decode errors.
- [x] Implement SSE frame parsing without assuming network chunk boundaries.
- [ ] Extract reusable transport/retry policy if multiple providers need it.

## Phase 4 — Provider abstraction

- [x] Establish a provider-neutral `LanguageModel` contract.
- [ ] Add provider registry and configurable model routing.
- [ ] Add explicit capability discovery and unsupported-feature errors.

## Phase 5 — OpenAI-compatible provider

- [x] Non-streaming chat completions.
- [x] Tool definitions and tool-call response parsing.
- [x] JSON object and JSON Schema response-format serialization.
- [x] SSE text/tool-call/usage event normalization.
- [ ] Add recorded contract fixtures for multiple compatible services.
- [ ] Verify model-specific `max_tokens` versus `max_completion_tokens` behavior.

## Phase 6 — Anthropic provider

- [ ] Add Messages API adapter.
- [ ] Normalize content blocks, tool use, usage, and stop reasons.
- [ ] Add streaming event contract tests.

## Phase 7 — Streaming API hardening

- [x] Expose a typed stream interface.
- [x] Parse arbitrary SSE frame boundaries.
- [ ] Add richer stream lifecycle events and usage-finalization guarantees.
- [ ] Add backpressure and cancellation tests.

## Phase 8 — Structured output

- [x] Represent provider-native JSON/JSON Schema response formats.
- [ ] Add a typed Serde decode/validation helper.
- [ ] Add optional schema generation integration.

## Phase 9 — Tool system

- [x] Define typed-by-contract tool descriptors with JSON input schemas.
- [x] Add async tool handlers and registry validation.
- [x] Reject unregistered tool calls.
- [ ] Add typed derive/macro support and tool timeout policies.
- [ ] Add concurrency policy and parallel execution.

## Phase 10 — Agent runtime

- [x] Add a bounded tool-calling loop.
- [x] Preserve assistant and tool messages in the conversation.
- [x] Aggregate token usage across iterations.
- [ ] Add streaming agent events and cancellation.
- [ ] Add loop policy hooks and richer run state.

## Phase 11 — Human approval and hooks

- [ ] Add approval-required tool metadata.
- [ ] Add pause/resume API and external input hooks.
- [ ] Add tests for denied, approved, timed-out, and cancelled actions.

## Phase 12 — Subagents

- [ ] Add nested agent composition.
- [ ] Define child context isolation and delegated tools.
- [ ] Add child event forwarding and budgets.

## Phase 13 — Provider expansion and gateway

- [ ] Add Anthropic direct provider.
- [ ] Add Vercel AI Gateway adapter.
- [ ] Add OpenRouter configuration and compatibility tests.
- [ ] Add Ollama and Gemini adapters.

## Phase 14 — Multimodal operations

- [x] Add image URL message part to core protocol.
- [ ] Add audio input/output and transcription contracts.
- [ ] Add embeddings and reranking.
- [ ] Add video and file/document inputs.

## Phase 15 — MCP

- [ ] Add MCP client integration.
- [ ] Add tool discovery and lifecycle management.
- [ ] Add resource and prompt support.

## Phase 16 — Memory and persistence

- [ ] Define storage traits for conversation history and run snapshots.
- [ ] Add checkpoint/restore interfaces.
- [ ] Add optional SQLite and filesystem adapters.

## Phase 17 — UI and observability

- [ ] Add OpenTelemetry integration behind an optional feature.
- [ ] Add stable event serialization for frontend adapters.
- [ ] Add an AI SDK UI-compatible SSE adapter.

## Phase 18 — Reliability and performance

- [ ] Add fuzzing for response and SSE parsers.
- [ ] Add provider contract fixtures and transport failure tests.
- [ ] Add Criterion benchmarks for serialization, SSE parsing, and agent dispatch.
- [ ] Measure clean and incremental compile times.
- [ ] Add dependency, license, and supply-chain audits.

## Phase 19 — Beta release

- [ ] Freeze the initial public API surface.
- [ ] Verify crate names, owners, metadata, and README links on crates.io.
- [ ] Publish crates in dependency order.
- [ ] Publish migration and provider compatibility documentation.
- [ ] Tag `v0.1.0-beta.1` only after all release gates pass.

## Phase 20 — Stable release

- [ ] Stabilize model, message, event, tool, and agent contracts.
- [ ] Define and test semver policy.
- [ ] Complete security review and compatibility matrix.
- [ ] Publish `1.0.0` only when documented stability criteria are met.
