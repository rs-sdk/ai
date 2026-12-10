# Repository instructions

## Project principles

- Keep `ai-rust-core` provider-neutral. Never add `reqwest`, provider wire structs, API keys, or provider-specific assumptions to core.
- Keep provider HTTP and wire-format conversion inside provider crates.
- Keep tool execution opt-in: only registered tools may execute.
- Treat model output, tool names, tool arguments, and remote responses as untrusted input.
- Prefer small, explicit public APIs over broad convenience abstractions.
- Avoid introducing a dependency for functionality that can be implemented clearly with the standard library or an existing dependency.
- Do not claim a provider feature is supported without a contract test or documented limitation.

## Development workflow

Run before submitting a change:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
```

## Rust style

- Preserve the declared MSRV in workspace `Cargo.toml`.
- Use `Result<T, AiError>` for recoverable SDK errors.
- Do not use `unwrap()` or `expect()` in library code.
- Document public types and methods.
- Use `#[non_exhaustive]` for extensible public enums where appropriate.
- Avoid holding synchronous locks across `.await`.
- Never log credentials, authorization headers, or full secret-bearing request headers.
- Add tests for protocol serialization, malformed responses, and stream chunk boundaries.

## API changes

- Update `CHANGELOG.md`, README examples, and the relevant docs for user-visible behavior changes.
- Add migration notes for breaking changes.
- Keep crate versions aligned until an explicit independent-versioning policy is adopted.
