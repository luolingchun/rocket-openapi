# Release Guide

This file is the canonical, tool-independent procedure for preparing and publishing a
`rocket-openapi` release. It is written for both human maintainers and coding agents:
read it completely before bumping a version. No plugin, helper script, or private tooling
is required — follow the steps with ordinary file edits and Cargo commands.

## Scope

A release changes **exactly three files**:

| File | What changes |
| --- | --- |
| `Cargo.toml` | `[workspace.package] version` and the eight exact-pinned internal dependency versions |
| `Cargo.lock` | regenerated from the updated `Cargo.toml` |
| `CHANGELOG.md` | the `Unreleased` entries become a dated version section; compare links are refreshed |

Do **not** edit any other file as part of a release. In particular, `AGENTS.md` and
`.github/workflows/release.yml` contain example version strings; those are illustrative and
intentionally stay as they are. Source files, documentation pages, and other workflows are
left untouched.

## Versioning model

- All nine crates share one version declared once in `[workspace.package]` at the root.
  Every crate uses `version.workspace = true`; never introduce per-crate versions.
- The eight internal dependencies use exact pins (`version = "=X.Y.Z"`), never caret
  ranges. Cargo cannot inherit the workspace version inside a dependency entry, so those
  eight lines must be updated manually.
- The release tag is `vX.Y.Z` and must equal the single workspace version.
- crates.io versions are immutable: a bad release cannot be overwritten by re-tagging.

## Preconditions

1. The working tree is clean apart from the three release files. Run `git status --short`
   first; if unrelated files are modified, stop and ask the maintainer to commit or revert.
2. `CARGO_REGISTRY_TOKEN` is configured as a repository secret and the `release` GitHub
   environment exists.
3. The target version does not exist on crates.io and no `vX.Y.Z` tag exists locally or
   remotely.

## Procedure

### 1. Read the current version

In `Cargo.toml`, note `[workspace.package] version` (the current release) and confirm the
eight dependency lines all carry the same `=X.Y.Z` pin.

### 2. Bump `Cargo.toml`

Set `[workspace.package] version` to the new `X.Y.Z` and update all eight internal
dependencies from `version = "=old"` to `version = "=new"`. Verify with:

```bash
grep -c 'version = "=X.Y.Z"' Cargo.toml   # must print 8
```

### 3. Update `CHANGELOG.md`

Move the entries under `## [Unreleased]` into a new `## [X.Y.Z] - YYYY-MM-DD` section
(use today's date unless reproducing a past release). If `Unreleased` is empty, write
`- TBD.` under the new section. Keep the version list newest-first, and refresh the links
at the bottom so they read:

```text
[Unreleased]: https://github.com/luolingchun/rocket-openapi/compare/vX.Y.Z...HEAD
[X.Y.Z]: https://github.com/luolingchun/rocket-openapi/compare/vPREVIOUS...vX.Y.Z
```

Keep the existing link entry for `vPREVIOUS` unchanged.

### 4. Regenerate `Cargo.lock`

```bash
cargo check --workspace --all-features
```

Confirm all nine `rocket-openapi*` packages in `Cargo.lock` report `X.Y.Z`.

### 5. Verify

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
python -m zensical build --clean
```

All must pass. On Windows, a transient `LNK1104` linker error can be retried with `-j 1`.

### 6. Check the scope

Run `git status --short`. Only `Cargo.toml`, `Cargo.lock`, and `CHANGELOG.md` may appear.
If a fourth file changed, revert it and investigate before proceeding. Then review the
full diff:

```bash
git diff -- Cargo.toml Cargo.lock CHANGELOG.md
```

### 7. Hand off

Do not create a commit, tag, or push. Report the new version, the three changed files, and
the verification results. The maintainer then commits, merges to `main`, and pushes the
`vX.Y.Z` tag to trigger publishing.

## What the release workflow does

`.github/workflows/release.yml` runs on a `v*` tag or manual dispatch:

1. **Preflight** — checks that all nine crates share one version, that the tag matches it,
   and that publish metadata is present.
2. **Member crates** — `rest` and the seven UI crates each get an independent job chained
   by `needs` in dependency order. The chain avoids parallel bursts against crates.io's
   rate limiter, and a single failed job can be re-run on its own to resume the rest.
3. **Main crate** — one job `needs` all eight members (the fan-in), then publishes
   `rocket-openapi` once its dependencies are indexed.
4. **Release** — creates a GitHub Release with auto-generated notes and marks prereleases
   when the tag contains `-`.

Each publish job calls the reusable `.github/workflows/publish-crate.yml`, which:

- checks the crates.io HTTP API for an already-published version and skips it (the HTTP
  API is authoritative; `cargo search` reads a lagging index);
- retries `cargo publish` on HTTP 429 by parsing the advertised retry time from the error
  and sleeping until it passes, then re-attempting;
- treats a concurrent `already exists` result as success so re-runs are idempotent;
- waits for the version to become visible after publishing, so downstream crates resolve.

Because publishing is irreversible, never delete and re-tag to fix a bad release. Finish
every local check before the tag is pushed. If a run fails partway, re-run only the failed
job, or use manual dispatch with the existing tag to resume from the first unpublished crate.
