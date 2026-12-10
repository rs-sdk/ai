# Streaming

`Model::stream` returns an `AiStream`, a pinned stream of `Result<StreamEvent, AiError>` values.

```rust,no_run
use ai_rust::{Message, OpenAiProvider, StreamEvent};
use futures_util::StreamExt;

# async fn run() -> Result<(), Box<dyn std::error::Error>> {
let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
let model = provider.model("gpt-4.1");
let mut stream = model.stream(vec![Message::user("Hello")]).await?;
while let Some(item) = stream.next().await {
    match item? {
        StreamEvent::TextDelta { text } => print!("{text}"),
        StreamEvent::ToolCallDelta { index, .. } => eprintln!("tool call {index} updated"),
        StreamEvent::Usage { usage } => eprintln!("usage: {usage:?}"),
        StreamEvent::Finished { reason } => eprintln!("finished: {reason:?}"),
        _ => {}
    }
}
# Ok(())
# }
```

## Event semantics

- `TextDelta` contains a text fragment; concatenate fragments to reconstruct streamed text.
- `ToolCallDelta` contains partial information for a tool call. Provider chunks may omit an ID or name after the initial fragment. Accumulate by `index` and do not execute until the call has been fully assembled and validated.
- `Usage` is emitted only when the provider sends usage data.
- `Finished` marks a provider terminal condition. It may contain no finish reason when the provider only sends the SSE `[DONE]` sentinel.
- Transport and parse failures arrive as `Err` items.

The stream parser buffers raw bytes until a complete SSE frame is available, so network chunk boundaries do not need to align with event boundaries.
