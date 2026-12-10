# Contributing

Thanks for helping improve `ai-rust`.

## Before opening an issue

Search existing issues and discussions. For provider-specific bugs, include the provider name, endpoint type (never the secret URL query string), model ID, SDK version, and a redacted request/response sample.

## Development setup

- Rust toolchain: stable; minimum supported version is declared in the workspace manifest.
- No provider API key is needed for unit tests.
- Live provider tests must be opt-in and must never run in ordinary CI.

```bash
cargo fmt --all
cargo check --workspace --all-targets
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Pull requests

A pull request should:

1. Explain the user-visible problem and proposed behavior.
2. Include tests for new behavior and regressions.
3. Update docs and changelog when public behavior changes.
4. Avoid unrelated formatting or refactoring.
5. Avoid committing credentials, generated artifacts, or machine-specific files.

## Provider integrations

Provider adapters must:

- Implement shared core contracts without leaking provider types into core.
- Normalize common fields while preserving provider-specific metadata where useful.
- Handle non-success status codes and malformed JSON without panicking.
- Test normal responses, error responses, missing optional fields, and streaming boundaries.
- Document feature gaps and provider-specific behavior.

## Commit messages

Use Conventional Commits where practical, for example `feat(agent): add tool timeout policy` or `fix(openai): handle split SSE frames`.

## License

By contributing, you agree that your contributions are made available under the repository's Apache-2.0 license.
