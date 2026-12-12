# Changelog

All notable changes to shipout. Versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- First working slice: `shipout flatten`, `shipout check` (with `--anonymous` and `--json`) and
  `shipout pack`. Inlines `\input` and `\include`, drops comments without changing the typeset text,
  reports missing files, absolute paths, a missing `.bbl`, TODO markers and (for double-blind review)
  names, links, emails and acknowledgments, and writes a clean bundle for the venue and arXiv.
