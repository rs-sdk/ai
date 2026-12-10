# ai-rust

**A composable, async-first AI SDK and agent runtime for Rust.**

[![CI](https://github.com/rs-sdk/ai/actions/workflows/ci.yml/badge.svg)](https://github.com/rs-sdk/ai/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange.svg)](https://www.rust-lang.org/)

`ai-rust` provides a provider-neutral model API, normalized streaming events, typed tool execution, and a minimal agent loop. It is designed for Rust applications that need explicit types, predictable async behavior, and optional integrations. This is an independent implementation and is not affiliated with Vercel.

> **Status: early development.** The public API is not stable. The first implementation includes the core protocol, an OpenAI-compatible provider, and a tool-calling agent runtime. See [ROADMAP.md](ROADMAP.md) for planned work. Do not assume unimplemented providers or advanced features are available.

## Design goals

- **Rust-native:** owned types, `Result`, async traits, and Serde-based data models.
- **Provider-neutral core:** provider-specific HTTP and wire formats stay outside core.
- **Streaming-first:** normalized model events are exposed as a Rust `Stream`.
- **Composable:** model calls, tools, and agents can be used independently.
- **Optional dependencies:** integrations are feature-gated at the facade crate.
- **Explicit execution:** tool calls are dispatched only when a registered tool exists.

## Workspace

| Crate | Purpose |
|---|---|
| `ai-rust` | Public facade and feature selection |
| `ai-rust-core` | Shared messages, requests, responses, errors, and model trait |
| `ai-rust-provider-openai` | OpenAI and OpenAI-compatible Chat Completions adapter |
| `ai-rust-agent` | Typed tools and a bounded agent loop |

The provider adapter currently targets the Chat Completions-compatible `/chat/completions` endpoint. API-compatible services can differ in supported fields and behavior; see [provider notes](docs/providers.md).

## Installation

After the crates are published:

```toml
[dependencies]
ai-rust = "0.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
futures-util = "0.3" # needed by streaming examples
serde_json = "1"     # needed by tool examples
serde = { version = "1", features = ["derive"] } # needed by typed tool inputs
```

Before publication, use the repository as a Git dependency or build the workspace locally:

```toml
[dependencies]
ai-rust = { git = "https://github.com/rs-sdk/ai" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

## Quick start

```rust,no_run
use ai_rust::{Message, OpenAiProvider};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("OPENAI_API_KEY")?;
    let provider = OpenAiProvider::new(api_key);
    let model = provider.model("gpt-4.1");

    let response = model
        .generate(vec![Message::user("Explain Rust ownership in three sentences.")])
        .await?;

    println!("{}", response.message.text());
    Ok(())
}
```

Set `OPENAI_API_KEY` in your environment. Never commit API keys or `.env` files.

## Streaming

```rust,no_run
use ai_rust::{Message, OpenAiProvider, StreamEvent};
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
    let model = provider.model("gpt-4.1");
    let mut events = model.stream(vec![Message::user("Explain async Rust.")]).await?;

    while let Some(event) = events.next().await {
        match event? {
            StreamEvent::TextDelta { text } => print!("{text}"),
            StreamEvent::Finished { .. } => println!(),
            _ => {}
        }
    }
    Ok(())
}
```

The stream emits text deltas, partial tool-call information, usage when the provider sends it, and a terminal event. Usage-only chunks can be requested with `OpenAiProvider::with_stream_usage(true)`; that option is off by default for compatibility. Stream transport errors are returned as `Err` items. The HTTP adapter uses Reqwest and expects an active Tokio-compatible async runtime.

## Tools and agents

Tools have a JSON Schema input description and an async handler. `Tool::new` accepts raw JSON values; `Tool::typed` uses Serde to deserialize into a Rust input struct before calling the handler. The schema guides the model but does not replace handler-side validation or authorization.

```rust,no_run
use ai_rust::{Agent, Message, OpenAiProvider, Tool};
use serde_json::{json, Value};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
    let model = provider.model("gpt-4.1");

    let lookup = Tool::new(
        "lookup_project",
        "Look up a project by its name",
        json!({
            "type": "object",
            "properties": {"name": {"type": "string"}},
            "required": ["name"],
            "additionalProperties": false
        }),
        |input: Value| async move {
            let name = input.get("name").and_then(Value::as_str).unwrap_or("unknown");
            Ok(json!({"name": name, "status": "available"}))
        },
    );

    let agent = Agent::builder(model)
        .tool(lookup)
        .max_iterations(6)
        .build()?;

    let result = agent
        .run(vec![Message::user("Look up the ai-rust project.")])
        .await?;

    println!("{}", result.text());
    Ok(())
}
```

The initial agent executor runs tool calls sequentially and stops at the configured iteration limit. Approval workflows, parallel scheduling, persistent checkpoints, and resumable runs are future work.

## Feature flags

The `ai-rust` facade keeps integrations optional:

| Feature | Default | Enables |
|---|---:|---|
| `openai` | Yes | OpenAI-compatible provider |
| `agents` | Yes | Tool and agent runtime |

For a minimal protocol-only dependency:

```toml
ai-rust = { version = "0.1", default-features = false }
```

You can also depend on an individual workspace crate directly, for example `ai-rust-core`.

## Compatibility and security

- Minimum supported Rust version: **1.80** (subject to dependency MSRV changes until the first stable release).
- TLS uses Reqwest's Rustls backend by default.
- The SDK does not log or intentionally expose API keys.
- The SDK does not execute tools unless the application registers their handlers.
- Treat model output and tool arguments as untrusted input; validate and authorize them in your application.
- The OpenAI-compatible adapter is not a guarantee that every compatible service supports every request option.

Read [SECURITY.md](SECURITY.md), [architecture](docs/architecture.md), and [contributing](CONTRIBUTING.md) before production adoption.

## Development

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
```

See [AGENTS.md](AGENTS.md) for repository-specific coding rules and [ROADMAP.md](ROADMAP.md) for the implementation sequence.

## License

Apache-2.0. See [LICENSE](LICENSE).
