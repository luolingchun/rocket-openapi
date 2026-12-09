# Installation and Quick Start

## Dependencies

```toml
[dependencies]
rocket = { version = "0.5", features = ["json"] }
rocket-openapi = "0.1"
schemars = "1.2"
validator = { version = "0.21", features = ["derive"] }
```

| Dependency | Purpose |
| --- | --- |
| `rocket` | Routes, `#[launch]`, `Json`, and model derive macros |
| `rocket-openapi` | Method macros, `#[openapi]`, guards, `JsonSchema`, and documentation UIs |
| `schemars` | The `JsonSchema` derive generates code referencing `::schemars`; declare it directly |
| `validator` | The `JsonSchema` derive generates code referencing `::validator`; declare it directly |

`rocket-openapi` enables only the `swagger` feature by default. See [Documentation UIs](ui.md) for the others.

## Your first server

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

Key points:

- Put `#[openapi]` above `#[launch]`; keep both attributes.
- Mount only your business routes. Documentation routes are mounted by `#[openapi]`.
- Guards are tuple structs: use `query.0` to get the model.

## Run it

```bash
cargo run
```

Visit:

| URL | Content |
| --- | --- |
| `http://localhost:8000/openapi` | Documentation index with enabled UIs |
| `http://localhost:8000/openapi/openapi.json` | OpenAPI 3.1 document |
| `http://localhost:8000/openapi/swagger` | Swagger UI (default feature) |

Check validation:

```bash
curl "http://localhost:8000/book?name=abc&age=5"   # 200
curl "http://localhost:8000/book?name=x&age=5"     # 422
```

## Custom document information

Replace `#[openapi]` with `#[openapi(api())]` and construct an `OpenAPI` value:

```rust
use rocket_openapi::{Info, OpenAPI, Tag};

fn api() -> OpenAPI {
    OpenAPI::new()
        .info(Info {
            title: "Book API".into(),
            version: "1.0.0".into(),
            ..Default::default()
        })
        .tags([Tag::new("books").description("Book operations")])
}

#[openapi(api())]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
```

Without `api()`, the behavior is `OpenAPI::new()` with default information fields. See [OpenAPI Configuration](openapi.md) for more options.

## Next steps

- [Models and Validation](models.md) — how one rule drives both the document and runtime validation.
- [Request Guards](request-guards.md) — path, body, form, header, and cookie usage.
