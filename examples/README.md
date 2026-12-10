# Examples

Runnable examples live beside the facade crate in `crates/ai-rust/examples/`:

- `chat.rs` — one non-streaming completion.
- `stream.rs` — consume normalized stream events.
- `agent.rs` — execute a registered tool through the agent loop.

Run with:

```bash
export OPENAI_API_KEY="..."
cargo run -p ai-rust --example chat
cargo run -p ai-rust --example stream
cargo run -p ai-rust --example agent
```
