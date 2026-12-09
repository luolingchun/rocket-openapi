# Documentation UIs

Seven UIs are available. Each is a separate crate controlled by a Cargo feature of the same name.

| Feature | UI | Route | Default |
| --- | --- | --- | --- |
| `swagger` | Swagger UI | `/openapi/swagger` | Yes |
| `redoc` | ReDoc | `/openapi/redoc` | No |
| `rapidoc` | RapiDoc | `/openapi/rapidoc` | No |
| `rapipdf` | RapiPDF | `/openapi/rapipdf` | No |
| `scalar` | Scalar | `/openapi/scalar` | No |
| `elements` | Stoplight Elements | `/openapi/elements` | No |
| `explorer` | OpenAPI Explorer | `/openapi/explorer` | No |

## Enabling and disabling

Swagger UI is enabled by default:

```toml
rocket-openapi = "0.1"
```

Enable only ReDoc and Scalar:

```toml
rocket-openapi = { version = "0.1", default-features = false, features = ["redoc", "scalar"] }
```

Enable all UIs:

```toml
rocket-openapi = { version = "0.1", features = [
    "swagger", "redoc", "rapidoc", "rapipdf", "scalar", "elements", "explorer"
] }
```

Disable every UI:

```toml
rocket-openapi = { version = "0.1", default-features = false }
```

The `/openapi` index still loads and shows a notice; `/openapi/openapi.json` keeps working.

## Index page

Visiting `/openapi` shows a dark grid of cards:

- One card per enabled UI feature.
- Each card uses the SVG logo shipped in that UI crate, inlined into the HTML with `include_str!`.
- With only one or two UIs, the cards are centered automatically.

## Offline assets

Every UI's JavaScript and CSS lives in its crate's `assets/` directory and is **compiled into the executable** with `include_bytes!`.

Runtime asset paths:

```text
/openapi/assets/<ui>/<path>
```

For example:

```text
/openapi/assets/swagger/swagger-ui-bundle.js
```

How a request is handled:

1. Dispatch by `ui` to the matching crate's `asset(path)`.
2. `asset()` looks up the file name in a whitelist of embedded bytes; a miss returns `None` and Rocket responds 404.
3. `Content-Type` is derived from the extension: `.css` → `text/css`, anything else → `text/javascript`.

**No `assets/` directory is needed for deployment.** The executable contains everything and never contacts a CDN. Changing JS/CSS therefore requires a rebuild.

## Public interface of a UI crate

Each `rocket-openapi-<ui>` crate exports:

```rust
pub const LOGO: &str;
pub fn asset(path: &str) -> Option<&'static [u8]>;
pub fn <name>_ui(spec_url: &str) -> rocket::response::content::RawHtml<String>;
```

The main crate re-exports the `<name>_ui` functions, so normal users depend only on `rocket-openapi`.

With the `redoc` feature enabled:

```rust
use rocket_openapi::redoc_ui;

let html = redoc_ui("/openapi/openapi.json");
```

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| UI route returns 404 | The feature is disabled; check `Cargo.toml` |
| Blank page or missing styles | A reverse proxy is rewriting `/openapi/assets/` |
| MIME-type errors in the console | A custom handler replaced the asset route; use `openapi_routes!()` or `#[openapi]` |
| Assets 404 after deployment | The old binary is still running; rebuild and deploy the new executable |
