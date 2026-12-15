# Changelog

All notable changes to shipout. Versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- `check --venue neurips|iclr|icml|cvpr|acl` checks the venue style switch: `venue-mode` when the style is in review mode for a camera-ready (or camera-ready mode with `--anonymous`), `venue-style` when the style file is not loaded. Each profile cites its source and check date.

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
