# Contributing

Thanks for helping. paper-pipeline (the shared library of the paper pipeline) is maintained by one person and a set of agents, so small,
focused pull requests with tests get merged fastest. Please read the
[Code of Conduct](CODE_OF_CONDUCT.md); security reports go through
[SECURITY.md](SECURITY.md), never a public issue.

## Setup

You need Rust 1.92 or later (`rustup`).

```bash
git clone https://github.com/Amet13/paper-pipeline && cd paper-pipeline
cargo build
cargo test --workspace
```

Before you push, run what CI runs:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
bash scripts/sync-shared.sh --check ..
```

## Where things live

See [AGENTS.md](AGENTS.md) for the layout and rules, and [docs/pipeline.md](docs/pipeline.md)
for how this library fits the tools. Repository settings and conventions shared by every tool
in the pipeline are in [docs/repo-standards.md](docs/repo-standards.md).

## The most useful contribution: a small project that fails

If `pipeline-core` read a `.tex` file wrongly, send the smallest input that shows it (a few
lines of `.tex`) and what you expected.

## Rules for changes

- Fixed rules, no guessing: when the library cannot tell, it says so.
- Treat input files as untrusted: keep reads bounded and inside the project root.
- No network access and no telemetry.
- Add or update a test for every behaviour change; never skip or loosen a test to get green.
- Add a line to `CHANGELOG.md` under `## Unreleased` for changes the tools can see.
- Use plain English in user-facing text. Errors say what to do next.
