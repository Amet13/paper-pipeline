# Contributing

Small, focused pull requests with tests get merged fastest. Security reports go through
[SECURITY.md](SECURITY.md), never a public issue.

```bash
git clone https://github.com/Amet13/shipout && cd shipout
cargo test --workspace
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings
```

shipout is one of four tools for the same paper; see [docs/pipeline.md](docs/pipeline.md).
