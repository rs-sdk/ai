#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${CARGO_REGISTRY_TOKEN:-}" ]]; then
  echo "CARGO_REGISTRY_TOKEN must be set in the environment." >&2
  exit 1
fi

cargo fmt --all -- --check
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings

publish_one() {
  local package="$1"
  cargo publish -p "$package"
  echo
  echo "Wait until https://crates.io/crates/${package} is visible in the crates.io index."
  read -r -p "Press Enter to continue with the next dependent crate... "
}

# Publish in dependency order and verify index visibility between packages.
publish_one ai-rust-core
publish_one ai-rust-provider-openai
publish_one ai-rust-agent
cargo publish -p ai-rust
