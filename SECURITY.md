# Security policy

This repository is a shared library (`pipeline-core`, schemas, design system, CI scripts). It ships no
binary, makes no network calls and has no telemetry. Vulnerabilities in the tools themselves go to
their own repositories.

## Reporting a vulnerability

Please report vulnerabilities privately through
[GitHub security advisories](https://github.com/Amet13/paper-pipeline/security/advisories/new).
Do not open a public issue.

Include what you found, how to reproduce it (a minimal project is enough) and the impact you
expect. You should get a first reply within 7 days.

## Scope

- The `pipeline-core` crate, which the three tools build on.
- The repository's workflows and shared scripts.

## Threat model

| Threat | Mitigation |
|---|---|
| Hostile or oversized input files | Parsers keep their input bounded; limits on size, depth and counts. |
| Path traversal (paths named in config or in the paper) | Paths named inside a project stay inside the project folder; symlinks leaving it are refused. |
| Unwanted writes | Only commands documented as writing do so; each has a dry-run or check mode. |
| Leaking paper content | No network access, no telemetry, no model calls. |
| Supply chain | `cargo-deny` (licences, advisories, sources) in CI, Dependabot with a 7-day cooldown, SHA-pinned Actions, protected tags. |
| Workflow abuse | Read-only default token, least-privilege `permissions`, `persist-credentials: false`, no `pull_request_target`, protected-file guard on automerge, CodeQL for workflows. |

## Supported versions

| Version | Security fixes |
|---|---|
| Latest `main` | Yes |
