use ai_rust::{Message, OpenAiProvider};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
    let model = provider.model("gpt-4.1");
    let response = model
        .generate(vec![Message::user("Give me three concise Rust learning tips.")])
        .await?;

    println!("{}", response.message.text());
    eprintln!("usage: {:?}", response.usage);
    Ok(())
}
