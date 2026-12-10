use ai_rust::{Agent, Message, OpenAiProvider, Tool};
use serde_json::{json, Value};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = OpenAiProvider::new(std::env::var("OPENAI_API_KEY")?);
    let model = provider.model("gpt-4.1");
    let lookup = Tool::new(
        "lookup_status",
        "Return a sample service status",
        json!({
            "type": "object",
            "properties": {"service": {"type": "string"}},
            "required": ["service"],
            "additionalProperties": false
        }),
        |input: Value| async move {
            let service = input.get("service").and_then(Value::as_str).unwrap_or("unknown");
            Ok(json!({"service": service, "status": "operational"}))
        },
    );

    let agent = Agent::builder(model)
        .tool(lookup)
        .max_iterations(5)
        .build()?;
    let result = agent
        .run(vec![Message::user("Check the status of the search service.")])
        .await?;
    println!("{}", result.text());
    Ok(())
}
