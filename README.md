<div align="center">
    <a href="https://luolingchun.github.io/rocket-openapi/" target="_blank">
        <img class="off-glb" src="./docs/images/logo-text.svg" 
             width="60%" height="auto" alt="logo">
    </a>
</div>
<p align="center">
    <em>A simple API framework based on Rocket.</em>
</p>

OpenAPI 3.1 documentation, request model validation, and offline documentation UIs for [Rocket](https://rocket.rs/).

Keep the native Rocket style: routes still use `#[get]` / `#[post]` and startup still uses `#[launch]`. This library
only adds OpenAPI, validation, and documentation UIs.

## Features

- **Native integration**: the five method macros generate a Rocket route and an OpenAPI operation from one declaration;
  `#[openapi]` collects and registers the document automatically.
- **One rule, two effects**: `#[derive(JsonSchema)]` turns `#[validate(...)]` field rules into both OpenAPI constraints
  and a runtime `Validate` implementation.
- **Simple guards**: `Query<T>` / `Body<T>` / `Path<T>` / `Form<T>` / `Header<T>` / `Cookie<T>` deserialize, validate,
  and return 422 on failure.
- **Zero-configuration docs**: `/openapi` index, `/openapi/openapi.json`, and seven optional UI routes are mounted
  automatically.
- **True single-binary deployment**: UI JavaScript and CSS are compiled into the executable with `include_bytes!`; no
  disk reads and no CDN at runtime.
- **Compile-time options**: each UI is a Cargo feature; disabled UIs are not compiled and not mounted.

## Installation

```toml
[dependencies]
rocket = { version = "0.5", features = ["json"] }
rocket-openapi = "0.1"
schemars = "1.2"
validator = { version = "0.21", features = ["derive"] }
```

`schemars` and `validator` must be declared directly in your `Cargo.toml`: the `JsonSchema` derive generates code that
references `::schemars` and `::validator`.

### UI features

| Feature    | UI                 | Route               | Default |
|------------|--------------------|---------------------|---------|
| `swagger`  | Swagger UI         | `/openapi/swagger`  | Yes     |
| `redoc`    | ReDoc              | `/openapi/redoc`    | No      |
| `rapidoc`  | RapiDoc            | `/openapi/rapidoc`  | No      |
| `rapipdf`  | RapiPDF            | `/openapi/rapipdf`  | No      |
| `scalar`   | Scalar             | `/openapi/scalar`   | No      |
| `elements` | Stoplight Elements | `/openapi/elements` | No      |
| `explorer` | OpenAPI Explorer   | `/openapi/explorer` | No      |

The default feature is `swagger`. To enable only specific UIs:

```toml
rocket-openapi = { version = "0.1", default-features = false, features = ["redoc", "scalar"] }
```

To enable all UIs: `features = ["swagger", "redoc", "rapidoc", "rapipdf", "scalar", "elements", "explorer"]`.

## Quick start

```rust
use rocket::launch;
use rocket::serde::json::Json;
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Query;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    /// Book name, at least 2 characters
    #[validate(length(min = 2))]
    name: String,
    age: i64,
}

#[get("/book", summary = "Get a book", tags = ["books"])]
async fn get_book(query: Query<BookModel>) -> Json<BookModel> {
    Json(query.0)
}

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
```

After running the server:

- Documentation index: <http://localhost:8000/openapi>
- OpenAPI JSON: <http://localhost:8000/openapi/openapi.json>

`#[validate(length(min = 2))]` writes `minLength` into the JSON Schema and validates at runtime, so `?name=x`
returns 422.

## Documentation

Full developer documentation: <https://luolingchun.github.io/rocket-openapi/>

Build it locally:

```bash
pip install zensical
zensical serve
```

## Examples

Runnable examples in `examples/`:

| Example             | Description                              | Run                                     |
|---------------------|------------------------------------------|-----------------------------------------|
| `simple_demo`       | Minimal GET route with documentation UIs | `cargo run --example simple_demo`       |
| `restapi_demo`      | The five HTTP method macros              | `cargo run --example restapi_demo`      |
| `request_body_demo` | JSON request bodies                      | `cargo run --example request_body_demo` |
| `query_list_demo`   | Query parameters and an `/api` prefix    | `cargo run --example query_list_demo`   |
| `form_demo`         | Forms and file uploads                   | `cargo run --example form_demo`         |
| `upload_file_demo`  | Binary schema for file fields            | `cargo run --example upload_file_demo`  |
| `response_demo`     | Custom response definitions              | `cargo run --example response_demo`     |

## Project layout

```text
src/                             main crate: runtime, routes, models, request guards
crates/rocket-openapi-rest/      proc macros: method macros, #[openapi], JsonSchema derive
crates/rocket-openapi-<ui>/      seven optional UI crates: HTML templates and embedded assets
examples/                        runnable examples
tests/                           integration tests
docs/                            Zensical documentation sources
```

Users depend only on `rocket-openapi`; the proc-macro crate and UI crates are organized by it.

## License

[MIT](LICENSE)
