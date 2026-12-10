use ai_rust::{Message, OpenAiProvider, StreamEvent};
use futures_util::StreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
    let model = provider.model("gpt-4.1");
    let mut stream = model.stream(vec![Message::user("Explain ownership in Rust.")]).await?;

    while let Some(event) = stream.next().await {
        match event? {
            StreamEvent::TextDelta { text } => print!("{text}"),
            StreamEvent::Finished { .. } => println!(),
            StreamEvent::Usage { usage } => eprintln!("\nusage: {usage:?}"),
            StreamEvent::ToolCallDelta { index, .. } => eprintln!("tool call {index} updated"),
            _ => {}
        }
    }
    Ok(())
}
