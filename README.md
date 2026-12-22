<div align="center">

# paper-pipeline ▮

**The shared library and standards of the paper pipeline.**

The three tools:
[paperlock](https://github.com/Amet13/paperlock) → [overfull](https://github.com/Amet13/overfull) → [proofback](https://github.com/Amet13/proofback)

</div>

This repository is not a tool you install. It is what paperlock, overfull and proofback
share, kept in one place so the three stay consistent.

| What | Where | Used for |
|---|---|---|
| `pipeline-core` | [`crates/pipeline-core`](crates/pipeline-core) | Rust crate: a LaTeX reader (comments, `{...}` groups, `\cmd{arg}` calls, no macro expansion) and the shared `Severity`. |
| Finding format | [`shared/finding-v1.schema.json`](shared/finding-v1.schema.json) | The `paper-pipeline/finding/v1` JSON every tool prints with `--json`. |
| Design system CSS | [`shared/pipeline.shared.css`](shared/pipeline.shared.css) | One stylesheet carried by the sites of all three tools. |
| Site fonts and theme script | [`shared/fonts`](shared/fonts), [`shared/theme.js`](shared/theme.js) | Carried by the sites of paperlock and proofback. |
| Automation | `shared/*.yml`, `shared/*.sh` | Merge, release proposal and watchdog (paperlock, proofback); weekly coverage and mutation testing (all three). Each repo keeps its own `repo.sh`, `protected-files.sh` and `release.sh`. |
| Repository standards | [`shared/repo-standards.md`](shared/repo-standards.md), CI scripts, code of conduct | The same GitHub setup in every repo. |

## Syncing shared files

`shared/MANIFEST` says which file goes where. To change one, edit it in `shared/`, run
`scripts/sync-shared.sh <parent-dir>` (a folder holding checkouts of the four repos; `--check` only
reports differences) and open one PR per repo. The design-system CSS is versioned: changing it
means updating `VERSION` and `HASH` in `crates/pipeline-core/tests/design.rs` and every repo
together. See [AGENTS.md](AGENTS.md) and [docs/pipeline.md](docs/pipeline.md).

## Using `pipeline-core`

```toml
[dependencies]
pipeline-core = { version = "0.3.0", git = "https://github.com/Amet13/paper-pipeline", rev = "<commit>" }
```

Pin a commit; the crate is not on crates.io and the hub has no releases or tags.

## License

MIT. Contributing: [CONTRIBUTING.md](CONTRIBUTING.md). Security: [SECURITY.md](SECURITY.md).
