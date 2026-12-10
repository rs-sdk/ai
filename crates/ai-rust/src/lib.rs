//! Composable, async-first AI SDK and agent runtime for Rust.
//!
//! The facade re-exports provider-neutral core types and optionally selected
//! provider and agent integrations. Disable default features to keep the
//! dependency graph minimal.

pub use ai_rust_core::*;

#[cfg(feature = "agents")]
pub use ai_rust_agent::{Agent, AgentBuilder, AgentResult, Tool};

#[cfg(feature = "openai")]
pub use ai_rust_provider_openai::OpenAiProvider;
