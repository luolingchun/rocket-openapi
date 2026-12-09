# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.3] - 2026-12-09

### Changed

- Reworked the release workflow into a single publish job that releases member crates in
  dependency order before the main crate. A re-run is now idempotent: an
  `already exists on crates.io` error is treated as success, so a partial release resumes.

## [0.1.2] - 2026-12-09

### Changed

- Publishing is now idempotent: an `already exists on crates.io` error is treated as success,
  so re-running a partial release resumes instead of failing.

## [0.1.1] - 2026-12-09

### Added

- Native Rocket method macros (`#[get]`, `#[post]`, `#[put]`, `#[patch]`, `#[delete]`) and
  `#[openapi]` for automatic route registration and OpenAPI 3.1 document generation.
- Request guards `Query<T>`, `Body<T>`, `Path<T>`, `Form<T>`, `Header<T>`, and `Cookie<T>` with
  automatic validation and Rocket-style 422 responses.
- `JsonSchema` derive that turns `#[validate(...)]` rules into both schema constraints and a
  runtime `Validate` implementation.
- Seven offline documentation UIs behind Cargo features: Swagger UI (default), ReDoc, RapiDoc,
  RapiPDF, Scalar, Stoplight Elements, and OpenAPI Explorer. Assets are embedded in the binary.
- Unified `/openapi` documentation root with an index page, JSON spec, UI routes, and asset routes.
- Zensical documentation site, GitHub Pages deployment, and CI for formatting, Clippy, three
  feature combinations, and docs builds.
- Workspace-wide version management with exact internal dependency pins and an automated
  crates.io release workflow.

## [0.1.0] - 2026-12-02

### Added

- Initial release.

[Unreleased]: https://github.com/luolingchun/rocket-openapi/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/luolingchun/rocket-openapi/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/luolingchun/rocket-openapi/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/luolingchun/rocket-openapi/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/luolingchun/rocket-openapi/releases/tag/v0.1.0
