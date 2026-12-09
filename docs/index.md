<div align="center">
    <img class="off-glb" src="./images/logo-text.svg" 
             width="60%" height="auto" alt="logo">
</div>
<p align="center">
    <em>A simple API framework based on Rocket.</em>
</p>

OpenAPI 3.1 documentation for Rocket. It keeps the native Rocket style and adds three things: **API documentation**,
**request model validation**, and **offline documentation UIs**.

## At a glance

```rust
#[get("/book", summary = "Get a book")]
async fn get_book(query: Query<BookModel>) -> Json<BookModel> { /* ... */ }

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
```

- `#[get]` generates a Rocket route and an OpenAPI operation at the same time.
- `#[derive(JsonSchema)]` gives `BookModel` both a JSON Schema and runtime validation.
- `#[openapi]` collects every registered route and mounts the `/openapi` documentation site.

No manual operation registration, no hand-written schemas, and no custom `launch` wrapper.

## Core capabilities

| Capability                 | Provided by                                                          |
|----------------------------|----------------------------------------------------------------------|
| Five method macros         | `rocket_openapi::rest::{get, post, put, patch, delete}`              |
| Request guards             | `rocket_openapi::request::{Path, Query, Body, Form, Header, Cookie}` |
| Models and validation      | `#[derive(JsonSchema)]` + `#[validate(...)]`                         |
| Documentation registration | `#[openapi]` or `#[openapi(api())]`                                  |
| Documentation routes       | `/openapi`, `/openapi/openapi.json`, seven UI routes                 |
| Offline UIs                | Seven optional features; JS/CSS compiled into the binary             |

## Reading order

1. [Installation and Quick Start](getting-started.md) — dependencies and the first running server.
2. [Models and Validation](models.md) — `JsonSchema`, field rules, and descriptions.
3. [Request Guards](request-guards.md) — path, body, form, header, and cookie guards.
4. [Routes and Method Macros](routes.md) — macro arguments and response definitions.
5. [OpenAPI Configuration](openapi.md) — custom info, tags, servers, and error models.
6. [Documentation UIs](ui.md) — seven UIs, feature flags, and asset routes.
7. [Deployment](deployment.md) — single-binary deployment and runtime behavior.
8. [API Reference](reference.md) — precise import paths and signatures for lookup.

## Conventions

- Rocket owns assembly: write `#[openapi]` above `#[launch]`, with `launch` imported from `rocket`.
- A `///` doc comment generates an OpenAPI `description`; a `//` comment does not.
- Validation rules use `#[validate(...)]` from `validator` 0.21.
- Extension fields, a custom `launch` macro, and field-level attribute macros are not provided.

## License

MIT.
