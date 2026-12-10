# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Added

- Initial Cargo workspace and public `ai-rust` facade.
- Provider-neutral core message, request, response, error, and stream types.
- OpenAI-compatible Chat Completions adapter with non-streaming and SSE streaming.
- Typed tool abstraction and bounded sequential agent loop.
- CI, contribution guidance, architecture documentation, and release checklist.

### Notes

- API is experimental and may change before `0.1.0`.
- Anthropic, Gemini, gateway, MCP, multimodal, approval, and durable execution integrations are planned, not implemented in this initial workspace.
