# Changelog

All notable changes to the paper-pipeline shared library. Versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Fixed

- `finding-v1.schema.json` no longer requires `file` and `line`, which findings without a place in a file never had. overfull carries the same copy now instead of its own.
- `each_code_line` skips `verbatim`, `Verbatim`, `lstlisting` and `minted` blocks and everything after `\verb`, so tools no longer read commands from code samples.
- New `tex::mask`, which `each_code_line` now uses: only the `\verb|..|` itself is skipped, not the rest of its line, and `\verbatiminput` no longer counts as `\verb`. The `comment` environment, `\iffalse..\fi` and text after `\end{document}` are skipped too, and `%` inside `\url` is not a comment.

### Changed

- New shared look for the three tool sites: white and dark green, Source Serif, Source Sans and Source Code Pro, and styles for the "try it on the page" hero. `tokens.shared.css` is now synced from `shared/` too.
- The hub is library-only and has no release cycle: no versions, tags or GitHub Releases (the old shipout `v0.x`, `v2.x` and `v3.x` tags and releases are deleted and the `release tags` ruleset is removed); the tools pin `pipeline-core` by commit. CI is trimmed to fmt, clippy, test, `sync-shared --check` and `cargo-deny`; CodeQL, Scorecard, the code-scanning mirror, the MSRV job, the Windows and macOS runs and the dev container are gone.

### Removed

- The GitHub Pages site (`site/`, the Website workflow and its checks). The hub is a library, so the README is its front page; the other tools' sites link to the repository.
- The `shipout` command, its GitHub Action, install scripts and release workflows. Use `overfull pack` (same job: flatten, strip comments, bundle for the venue and arXiv). This repository is now the shared library only.

### Changed

- The repository is renamed from shipout to paper-pipeline: all links, install scripts, the Action reference (`Amet13/paper-pipeline`), the Pages site and the shared pipeline docs now say so. The pipeline is three tools (paperlock, overfull, proofback) plus this hub; `shipout` stays as a command here until it folds into `overfull pack`.
- `shared/ and `scripts/sync-shared.sh`: this repo is the hub of the paper pipeline and keeps the one copy of the files all four tools carry.
- `crates/pipeline-core`: the LaTeX reader and finding severity move into a shared crate, the start of a common library for the four pipeline tools.

### Added

- `pack` runs `check` first and refuses (exit 2, nothing written) when it reports errors; `--anonymous` and `--venue` add rules and `--force` packs anyway. It also writes `shipout-manifest.json` with the size and SHA-256 of every file in the bundle.
- GitHub Action (`action.yml`) with the shared inputs `path`, `main` and `json`, plus `anonymous`: `uses: Amet13/paper-pipeline@main`. It builds shipout from the action's source, prints findings and fails the step when `check` reports any.

### Fixed

- `action.yml` was invalid YAML (an unquoted colon in the description), so GitHub could not load the Action; the description is quoted now.
- `strip` and `pack` no longer keep every later comment when a verbatim environment opens and closes on the same line, which could leave comments in an anonymous bundle.

## 0.3.0 - 2026-12-15

### Added

- `check --venue neurips|iclr|icml|cvpr|acl` checks the venue style switch: `venue-mode` when the style is in review mode for a camera-ready (or camera-ready mode with `--anonymous`), `venue-style` when the style file is not loaded. Each profile cites its source and check date.

### Changed

- Version line: shipout, overfull, proofback and paperlock now share one release cycle and version line, starting with 0.3.0 for all four. The earlier 2.x and 3.x tags belong to a former project of this repository. No change in output.
- Site: one header, hero, footer and page width on all four tool sites (design system v4); the website deploys after CI finishes on `main`.

## 0.2.0 - 2026-12-14

### Added

- `check --json` follows the shared finding format `paper-pipeline/finding/v1`: every finding has `tool`, `severity`, `fix_hint` and `docs_url` next to `rule`, `file`, `line` and `message`. The schema is vendored in `docs/schemas/finding-v1.schema.json`.
- `shipout check` reports `leftover-comment` (comments that would ship) and `unused-file` (`.tex` files no `\input` reaches).
- Repository: `.gitattributes` pins LF line endings so Windows checkouts hash the shared site CSS the same.
- Site: one design system for all four tool sites (`site/pipeline.shared.css`, shared byte for byte): the same pipeline bar on top, header, sections, terminal, table and pipeline cards, one accent colour per tool, one shared theme choice across the four sites. Changing it needs all four repositories updated together; a check records its hash.

- First working slice: `shipout flatten`, `shipout check` (with `--anonymous` and `--json`) and
  `shipout pack`. Inlines `\input` and `\include`, drops comments without changing the typeset text,
  reports missing files, absolute paths, a missing `.bbl`, TODO markers and (for double-blind review)
  names, links, emails and acknowledgments, and writes a clean bundle for the venue and arXiv.
