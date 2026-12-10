.PHONY: check fmt test clippy doc examples

check:
	cargo check --workspace --all-targets --all-features

fmt:
	cargo fmt --all -- --check

test:
	cargo test --workspace --all-features

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

doc:
	RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps

examples:
	cargo check -p ai-rust --examples --all-features
