<div align="center">

# paper-pipeline ▮

**The hub of the paper pipeline, and home of the `shipout` command.**

The three tools:
[paperlock](https://github.com/Amet13/paperlock) → [overfull](https://github.com/Amet13/overfull) → [proofback](https://github.com/Amet13/proofback)

</div>

This repository is the hub of the paper pipeline. It holds `crates/pipeline-core` and
`shared/`, the one copy of the files the three tools carry: the finding schema, the
repository standards, the site design system and two CI scripts (see [AGENTS.md](AGENTS.md)
and [docs/pipeline.md](docs/pipeline.md)).

It also ships `shipout`, the camera-ready and arXiv packer. Camera-ready and arXiv want one
tidy source: no comments, no leftover TODOs, every file present, a `.bbl`, nothing that
names you if the review is blind. `shipout` checks that and writes the bundle. It uses fixed
rules, never the network and never a model.

> **`shipout` is moving.** It is not a fourth tool: its features are being folded into
> `overfull pack` ([#71](https://github.com/Amet13/paper-pipeline/issues/71)), after which
> this repo keeps only `pipeline-core` and `shared/`. Until then it works as described below.
>
> **Status:** first working slice (flatten, check, pack).

## In one minute

```console
$ shipout check --anonymous paper/main.tex
paper/main.tex:3  todo-marker  Found TODO. Resolve it, or remove it before you ship.
paper/main.tex:4  author-block  This author block may list names. Check that the venue style hides it, or write Anonymous.
paper/main.tex:11  identity-link  A link to github.com/ can name you. Use an anonymous mirror ...

$ shipout pack paper/main.tex -o out/
main.tex
main.bbl
figures/plot.pdf
```

`out/` holds one flat `main.tex` without comments, the graphics it uses, the `.bbl` and any
local `.sty`, `.cls` or `.bst`. It never overwrites a folder that has files in it.
Try it on [`examples/paper`](examples/paper).

## Commands

| Command | What it does |
|---|---|
| `shipout check <main.tex>` | Reports findings. `--anonymous` adds the double-blind rules; `--json` prints JSON in the shared `paper-pipeline/finding/v1` format ([schema](docs/schemas/finding-v1.schema.json)). |
| `shipout flatten <main.tex>` | Inlines `\input` and `\include` (an `\include` gets `\clearpage` around it) and drops comments. `-o file`, `--keep-comments`. |
| `shipout pack <main.tex> -o dir` | Runs `check` first and writes nothing (exit 2) if it reports errors; `--anonymous`, `--venue` add rules, `--force` packs anyway. Writes the bundle and `shipout-manifest.json` (every file with size and SHA-256). Exit 1 if something it needs is missing. |

**Comments** are removed without changing the typeset text: a line that had code keeps a
bare `%`, a comment-only line and the `comment` environment disappear, `verbatim`-style
environments and `\verb` lines are left alone.

## Rules

| Rule | Meaning |
|---|---|
| `missing-input` | `\input` or `\include` names a file that is not in the project. |
| `missing-graphic` | `\includegraphics` finds no `.pdf`, `.png`, `.jpg`, `.jpeg` or `.eps`. |
| `absolute-path` | A path that starts at `/`, `~` or a drive letter. |
| `missing-bbl` | `\bibliography` is used but `<main>.bbl` is not next to the main file (arXiv does not run BibTeX). |
| `todo-marker` | `\todo`, `TODO`, `FIXME` or `XXX`, comments included. |
| `leftover-comment` | The file has `%` comments (other than markers). They ship in the source; `shipout pack` drops them. One finding per file. |
| `unused-file` | A `.tex` file in the project that no `\input` or `\include` reaches. |
| `venue-mode` | `--venue`: the venue style is in review mode for a camera-ready (or the other way round with `--anonymous`). |
| `venue-style` | `--venue`: the venue style file is not loaded. |
| `identity-link` | `--anonymous`: a link to GitHub, GitLab, Hugging Face, ORCID and similar. |
| `identity-email` | `--anonymous`: an email address. |
| `acknowledgments` | `--anonymous`: an acknowledgments section. |
| `author-block` | `--anonymous`: an `\author` or `\thanks` that may name people. Check it; the venue style may hide it. |

**Exit codes**: `0` nothing to report, `1` findings, `2` shipout could not run (for example an
`\input` cycle). Files named in the paper must stay inside the main file's folder.

Not yet: `\graphicspath`, `\subfile`, macros that build file names.

## Install

```bash
cargo install --git https://github.com/Amet13/paper-pipeline
```

Release binaries will follow.

## GitHub Action

```yaml
- uses: Amet13/paper-pipeline@main
  with:
    path: paper
    main: main.tex
    anonymous: true   # optional, double-blind rules
    json: shipout.json # optional
```

The step fails when `check` reports anything.

## The paper pipeline

shipout is one of four tools that cover a paper from experiment to camera-ready. See
[docs/pipeline.md](docs/pipeline.md).

## License

MIT. Contributing: [CONTRIBUTING.md](CONTRIBUTING.md). Security: [SECURITY.md](SECURITY.md).
