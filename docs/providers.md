# Providers

## Implemented: OpenAI-compatible Chat Completions

`ai-rust-provider-openai` sends requests to `{base_url}/chat/completions` and uses bearer-token authentication. The default base URL is `https://api.openai.com/v1`.

```rust,no_run
use ai_rust_provider_openai::OpenAiProvider;

let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
let model = provider.model("gpt-4.1");
# Ok::<(), Box<dyn std::error::Error>>(())
```

For a compatible endpoint:

```rust,no_run
use ai_rust_provider_openai::OpenAiProvider;

let provider = OpenAiProvider::new(std::env::var("COMPATIBLE_API_KEY")?)
    .with_base_url("https://example.invalid/v1");
let model = provider.model("your-model-id");
# let _ = model;
```

The base URL should include the API version path, such as `/v1`, but not the `/chat/completions` resource path. Use `with_timeout` to bound a request. Streaming usage chunks are opt-in with `with_stream_usage(true)` because some compatible services reject the `stream_options` field.

## Compatibility caveats

"OpenAI-compatible" is not a formal guarantee of identical behavior. Providers may differ in:

- Supported request fields and model names.
- `max_tokens` versus `max_completion_tokens` behavior.
- Tool calling and parallel tool-call support.
- JSON Schema dialects and strict-mode behavior.
- Image content formats and URL fetching rules.
- SSE usage events and finish-reason values.

Use only options verified for the selected service and model. The adapter returns provider errors rather than claiming unsupported behavior is successful.

## Planned providers

Anthropic, Vercel AI Gateway, OpenRouter, Ollama, and Gemini are planned. They are not included in the current implementation.
