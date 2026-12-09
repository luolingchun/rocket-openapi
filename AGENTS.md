# Agent Guide

This file defines the conventions and constraints for any agent working on this repository.
Read it completely before making changes. The rules below reflect decisions that were made
deliberately over many iterations; violating them will reintroduce bugs that were already fixed.

## 1. What this project is

`rocket-openapi` adds OpenAPI 3.1 documentation, request-model validation, and offline
documentation UIs to [Rocket](https://rocket.rs/) 0.5.

The single most important principle:

> **Keep the native Rocket style.** Routes use `#[get]` / `#[post]` / `#[put]` / `#[patch]` /
> `#[delete]` and startup uses `#[launch]` from `rocket`. This library only *adds* OpenAPI,
> validation, and documentation UIs. Never wrap or replace `#[launch]` with a custom macro.

Users depend on `rocket-openapi` alone. The proc-macro crate and the seven UI crates are
internal building blocks re-exported by the main crate.

## 2. Non-negotiable constraints

These are hard requirements. Do not "simplify" them away.

| # | Rule | Why |
|---|------|-----|
| 1 | Keep the five method macros and `#[openapi]` in the separate `crates/rocket-openapi-rest` proc-macro crate. | A `proc-macro = true` crate cannot be merged into the main crate (circular dependency). |
| 2 | Keep `Query<T>` / `Body<T>` / `Path<T>` / `Form<T>` / `Header<T>` / `Cookie<T>` **simple wrappers**. No `Validated*` types, no extra generic parameters. | The user requires the shortest possible call-site syntax. |
| 3 | `#[derive(JsonSchema)]` generates **both** the JSON Schema and the `validator::Validate` impl from the same `#[validate(...)]` rules. | This is what makes simple guards auto-validate. `Validate` and `JsonSchema` are conceptually independent, but here the derive emits both — do not split them into two required derives. |
| 4 | Keep the exported error type name `ValidationErrorModel`, with Rocket's default catcher body: `{"error":{"code":422,"reason":"...","description":"..."}}`. | Name and content were settled deliberately; do not rename to `RocketErrorModel` or revert to a field-error list. |
| 5 | All UI assets (JS/CSS) are compiled into the binary with `include_bytes!` and served as `Vec<u8>`. No runtime disk reads, no CDN. | Guarantees true single-binary deployment. |
| 6 | SVG logos live in each UI crate's `assets/` directory and are loaded with `include_str!`. The project brand logo lives in `docs/images/`. | Logos are inlined into the index page, not fetched by URL. |
| 7 | Documentation UIs are optional Cargo features. The default feature is **`swagger` only**. Disabled UIs must not be compiled or mounted. | Keeps the default dependency surface small. |
| 8 | All UI routes share the `/openapi` root: index page, `/openapi/openapi.json`, one route per enabled UI, and `/openapi/assets/<ui>/<path..>`. | Matches the unified documentation entry point. |
| 9 | All published output — README, docs, source comments, examples, test strings — is in **English**. The only exception is `.workbuddy/memory/`, which is internal work logging. | Explicit project convention. |
| 10 | Keep source, docs, comments, and examples free of any references to an external origin library, a non-Rust source language, temporary directories, or foreign file extensions. | Such traces were deliberately purged. |
| 11 | Rust source lines stay within **120 characters** (`rustfmt.toml`). | Enforced by `cargo fmt --all -- --check`. |
| 12 | All nine crates share one version via `[workspace.package]` in the root `Cargo.toml`; every crate uses `version.workspace = true`. Internal dependencies use exact pins (e.g. `version = "=0.1.0"`, never `^`). | Lockstep release with strict version alignment; prevents resolving a mismatched sibling crate. |
| 13 | The release tag `vX.Y.Z` must match the single workspace version; preflight verifies all crates agree. | One version source means one tag releases the whole workspace. |

## 3. Repository layout

```text
AGENTS.md                    agent conventions (this file)
.agents/RELEASE.md           tool-independent release procedure for humans and agents
CHANGELOG.md                 release history
README.md                    user-facing overview
src/
  lib.rs                     crate root, public exports, openapi_routes!, all HTTP handlers
  openapi.rs                 OpenAPI builder, registration, #[openapi] runtime support
  request.rs (mod request_impl)  six request guards + PathTemplate
  utils.rs                   schema/parameter collection, operationId helpers
  templates.rs               dark grid index page with inline SVG logos
  models/*.rs                one file per OpenAPI model (do not merge or split)
  shcema.rs                  binary-file schema helper (filename spelling is intentional)
  models/validation_error.rs 422 catcher model
crates/rocket-openapi-rest/  proc macros: five method macros, #[openapi], JsonSchema derive
crates/rocket-openapi-<ui>/  seven optional UI crates (HTML template + embedded assets)
examples/                    seven runnable demos
tests/                       integration tests (one file per feature area)
docs/                        nine Zensical documentation pages
docs/images/                 four rocket brand SVGs
zensical.toml                documentation site config (TOML, not mkdocs.yml)
.github/PULL_REQUEST_TEMPLATE.md PR checklist mirroring the CI gates
.github/workflows/docs.yml   GitHub Pages deployment workflow
.github/workflows/test.yml   CI on push and pull_request (fmt, three feature sets, docs build)
.github/workflows/release.yml crates.io publishing and GitHub Release
.github/workflows/publish-crate.yml reusable single-crate publisher (idempotent, 429-aware)
```

## 4. Public API map

| Path | Purpose |
| --- | --- |
| `rocket_openapi::OpenAPI`, `rocket_openapi::openapi` | document builder and registration macro |
| `rocket_openapi::rest::{get, post, put, patch, delete}` | method macros |
| `rocket_openapi::request::{Path, Query, Header, Cookie, Body, Form}` | request guards |
| `rocket_openapi::JsonSchema` | derive for schema + validation |
| `rocket_openapi::Validate` | re-export of `validator::Validate` |
| `rocket_openapi::schema::model_schema` | manual schema extraction |
| `rocket_openapi::validation_error_model::<T>()` | override the 422 error model |
| `rocket_openapi::openapi_routes!()` | documentation route collection |
| `rocket_openapi::<ui>_ui` | UI page builder, one per enabled feature |

Any downstream user's `Cargo.toml` must declare `schemars` and `validator` directly,
because the derive emits code referencing `::schemars` and `::validator`. Examples in
this repository can omit them because they belong to the main package.

## 5. Coding conventions

- Use `#[derive(Debug, Serialize, Deserialize, JsonSchema)]` for request/response models.
- Use `///` doc comments for descriptions. Plain `//` comments do **not** produce a
  `description` in the generated schema; use `#[schemars(description = "...")]` when a
  non-doc comment is required.
- Field validation uses validator syntax: `#[validate(length(min = 2))]`, and so on.
- `TempFile<'_>` fields map to a binary schema in the derive.
- Prefer adding a new file under `src/models/` over growing an existing model file.
- Match arms that are all `#[cfg]`-gated can make a `let` infer the never type `!`. Give the
  binding an explicit type (e.g. `let asset: &'static [u8] = ...`) and end the match with
  `}?;` so the no-feature build stays warning-free.
- Keep CSS/JS MIME types correct: `ContentType::CSS` is `text/css`;
  `ContentType::JavaScript` in Rocket 0.5 is `text/javascript` (not `application/javascript`).
  A wrong MIME makes browsers reject stylesheets and module scripts.

## 6. Feature matrix

```toml
default = ["swagger"]
swagger  -> rocket-openapi-swagger
redoc    -> rocket-openapi-redoc
rapidoc  -> rocket-openapi-rapidoc
rapipdf  -> rocket-openapi-rapipdf
scalar   -> rocket-openapi-scalar
elements -> rocket-openapi-elements
explorer -> rocket-openapi-explorer
```

Every new UI crate must export the same three items and be wired into all four places:
`LOGO: &str`, `asset(path: &str) -> Option<&'static [u8]>`, and `<name>_ui(spec_url: &str) -> RawHtml<String>`.
Then add: the Cargo feature and optional dependency (root `Cargo.toml`), the `pub use` and
`#[cfg]` route in `src/lib.rs`, the card in `src/templates.rs`, and the test assertions in
`tests/test_openapi.rs`.

## 7. Commands and definition of done

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets                      # default: swagger only
cargo test --all-targets --no-default-features
cargo test --all-targets --all-features
python -m zensical build --clean              # docs site
```

A change is complete only when **all** of the following hold:

1. `cargo fmt --all -- --check` passes; no line exceeds 120 characters.
2. `cargo clippy --all-targets --all-features -- -D warnings` passes.
3. All three feature combinations pass with no warnings.
4. `python -m zensical build --clean` reports no issues.
5. A keyword scan finds no forbidden traces (rule 10).
6. README/docs and code examples still match the actual API names and route paths.

### Environment notes

- On Windows, `cargo test` sometimes fails with `LNK1104` (the linker output file is briefly
  locked by antivirus/indexer). This is transient, not a code defect. Re-run with `-j 1`.
- In Git Bash, the `zensical` executable is not on `PATH`. Use `python -m zensical ...`.
- GitHub Actions uses `zensical build` directly after `pip install zensical`.
- `test.yml` runs on pushes to `main` and on every pull_request: fmt, clippy, three feature sets,
  docs build. Scoping `push` to `main` avoids duplicate runs when a PR branch is pushed.
- Keep string literals as plain Rust line-continuation strings; a single-argument `concat!` is
  rejected by Clippy's `useless_concat` lint.
- Before touching assets, note that `site/`, `.cache/`, and `target/` are generated and ignored.

## 8. Documentation system

- `zensical.toml` is a **TOML** config, not `mkdocs.yml`. Zensical is the successor to
  Material for MkDocs by the same author.
- `site_url` must end with a trailing slash: `https://luolingchun.github.io/rocket-openapi/`.
- Deployment: `.github/workflows/docs.yml` runs on pushes to `main` and manual dispatch.
  The repository's Pages source must be set to **GitHub Actions** in Settings.
- Docs structure: nine English pages — index, getting-started, models, request-guards,
  routes, openapi, ui, deployment, reference.
- Write for both humans and agents: use tables, complete copyable examples, and keep
  `docs/reference.md` in sync with exact import paths and signatures.
- The brand logo is `docs/images/logo-text.svg` (blue rocket + "rocket openapi"); the
  favicon and navbar logo use `docs/images/logo-blue.svg`.

## 9. Agent workflow

1. Read this file and the relevant source before editing.
2. Make the smallest change that satisfies the request; do not refactor unrelated code.
3. Run the verification commands above before reporting completion.
4. Do not modify generated outputs (`site/`, `.cache/`, `target/`) or commit them.
5. If a requested change conflicts with a rule in section 2, explain the conflict and ask
   before proceeding — do not silently override the constraint.
6. Keep `.workbuddy/` intact. It stores project-related data, not a temporary cache.
7. For releases, follow `.agents/RELEASE.md`. A bump changes only `Cargo.toml`, `Cargo.lock`,
   and `CHANGELOG.md`; do not edit any other file, and do not create commits or tags.
8. Commit messages use the conventional-commit subject style (`<type>: <short imperative
   summary>`), in English, single line. Do not commit unless the user asks.
9. Every commit is made on a fresh topic branch cut from an up-to-date `dev`:
   `git checkout dev` → `git fetch origin dev` → fast-forward to `origin/dev` →
   `git checkout -b <short-kebab-case-topic>` → commit. Never commit directly on `dev` or
   `main`. If `dev` has no upstream or the tree is dirty, stop and resolve that first;
   never commit on the current branch as a shortcut.

## 10. Quick reference: settled decisions

- No custom `launch` macro — `#[openapi]` + `#[launch]` from `rocket`.
- No custom `model` attribute — `#[derive(JsonSchema)]` with `#[validate(...)]` fields.
- No `Validated*` guards — validation is inside the plain guards.
- No field-error array shape — Rocket catcher shape in `ValidationErrorModel`.
- No external `ASSET_DIR` path — assets are embedded in the binary.
- No fixed grid positions for a single UI card — orphan cards are centered.
- No CDN URLs — everything is vendored under each UI crate's `assets/`.
- No per-crate version numbers or caret-ranged internal deps — workspace version inheritance + `=` pins.
- No release tooling beyond the checked-in workflow — no cargo-release, no release-plz.
