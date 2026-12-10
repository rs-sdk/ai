# Release process

## Pre-release checks

1. Confirm the intended crate names are available on crates.io and owned by the correct publisher account.
2. Review `CHANGELOG.md`, `ROADMAP.md`, package descriptions, repository URLs, and license metadata.
3. Run formatting, tests, Clippy, documentation, and package dry-runs.
4. Verify each crate archive contains the expected source, README, and license.
5. Ensure no credentials or local `.env` files are included.

```bash
cargo fmt --all -- --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo doc --workspace --all-features --no-deps
cargo package --workspace --list
cargo package -p ai-rust-core --allow-dirty
cargo package -p ai-rust-provider-openai --allow-dirty
cargo package -p ai-rust-agent --allow-dirty
cargo package -p ai-rust --allow-dirty
cargo publish --dry-run -p ai-rust-core
cargo publish --dry-run -p ai-rust-provider-openai
cargo publish --dry-run -p ai-rust-agent
cargo publish --dry-run -p ai-rust
```

## Publish order

Publish dependency crates first, then the facade:

1. `ai-rust-core`
2. `ai-rust-provider-openai`
3. `ai-rust-agent`
4. `ai-rust`

```bash
cargo publish -p ai-rust-core
cargo publish -p ai-rust-provider-openai
cargo publish -p ai-rust-agent
cargo publish -p ai-rust
```

Wait for each crate to become visible to the crates.io index before publishing dependents. Set `CARGO_REGISTRY_TOKEN` in the environment or CI secret store. Never place the token in a committed file.

## GitHub release

After all crates publish and smoke tests pass, create and push a version tag such as `v0.1.0-beta.1`, then create a GitHub release with the matching changelog notes.
