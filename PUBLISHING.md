# Publishing checklist

This repository is prepared for publication, but **no crates have been published by this scaffold**. Before creating a release:

- [ ] Confirm that the `ai-rust`, `ai-rust-core`, `ai-rust-agent`, and `ai-rust-provider-openai` crate names are available and assigned to the correct crates.io owner.
- [ ] Confirm maintainer identity, package metadata, homepage, and repository URLs.
- [ ] Install Rust 1.80+ and run `./scripts/check.sh`.
- [ ] Run `cargo package --list` for every package and inspect the resulting archives.
- [ ] Run live smoke tests against an authorized provider account.
- [ ] Configure `CRATES_IO_TOKEN` as a GitHub Actions secret named `CRATES_IO_TOKEN`.
- [ ] Publish dependency crates in the order documented in `docs/release.md`.
- [ ] Verify crate index availability and installation from crates.io before publishing dependents.
- [ ] Create a GitHub release only after published packages pass smoke tests.

Never commit a crates.io token or provider API key.

## Push the repository contents

The generated archive contains an `ai-rust/` directory. To populate the existing GitHub repository without keeping a nested directory:

```bash
git clone https://github.com/rs-sdk/ai.git
unzip ai-rust-repo.zip
cp -R ai-rust/. ai/
cd ai
git status
git add -A
git commit -m "feat: initialize Rust AI SDK workspace"
git push origin main
```

Review `git status` and the diff before committing. The command above assumes you have write access and that `main` is the intended default branch.
