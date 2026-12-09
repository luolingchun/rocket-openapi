# Routes and Method Macros

The method macros live in `rocket_openapi::rest`. Each macro generates one Rocket route and one OpenAPI operation.

| Macro | HTTP method |
| --- | --- |
| `#[get(path, ...)]` | GET |
| `#[post(path, ...)]` | POST |
| `#[put(path, ...)]` | PUT |
| `#[patch(path, ...)]` | PATCH |
| `#[delete(path, ...)]` | DELETE |

They are used like Rocket's native macros, with additional named arguments:

```rust
#[get("/book/<id>", summary = "Get a book", tags = ["books"])]
async fn get_book(path: Path<IdModel>) -> Json<Value> { /* ... */ }
```

## Named arguments

| Argument | Value type | Description |
| --- | --- | --- |
| `name` | String literal | Contributes to operationId; defaults to the function name |
| `summary` | String | Operation `summary` |
| `description` | String | Operation `description` |
| `tags` | `IntoTag` iterator | For example `["books"]` or `[Tag::new("books")]` |
| `external_docs` | `ExternalDocumentation` | External documentation |
| `operation_id` | String | Overrides the derived operationId |
| `deprecated` | Boolean | Marks the operation deprecated |
| `security` | Security requirement | OpenAPI `security` |
| `servers` | Server iterator | Operation-level `servers` |
| `responses` | `ResponseDefinitions` | Additional response definitions |
| `doc_ui` | `false` | Keeps the Rocket route but omits it from the document |
| `query` | Type path | Overrides the query model inferred from `Query<T>` |

Arguments not listed above are written to the matching `Operation` field.

### operationId

Without an explicit `operation_id`:

```text
operationId = sanitize(name + path) + "_" + lowercase(method)
```

`sanitize` replaces every character that is not alphanumeric or `_` with `_`. Example: `name = "get_book"`, `path = "/book"`, GET → `get_book_book_get`.

### Skipping documentation

```rust
#[get("/health", doc_ui = false)]
async fn health() -> &'static str { "ok" }
```

The route works normally but does not appear in the OpenAPI document.

### Overriding the query model

```rust
#[get("/search", query = SearchModel)]
async fn search(/* custom guards */) { /* ... */ }
```

`query = Model` is for cases where the documented model differs from the runtime guard type.

## Response definitions

Use `ResponseDefinitions` for additional responses:

```rust
use rocket_openapi::{OpenAPI, ResponseDefinitions};

#[post(
    "/book",
    responses = ResponseDefinitions::new()
        .description("200", "OK")
        .model::<BookModel>("201", "Created")
)]
async fn create(body: Body<BookModel>) -> Json<Value> { /* ... */ }
```

| Method | Effect |
| --- | --- |
| `.description(status, text)` | Description without a response body |
| `.model::<T>(status, text)` | Registers `T` and references its schema |
| `.raw(status, json_value)` | Writes the response object unchanged |

Document-wide responses go on `OpenAPI`:

```rust
fn api() -> OpenAPI {
    OpenAPI::new().responses(ResponseDefinitions::new().description("200", "OK"))
}
```

Route-level definitions win when a status code conflicts with a global definition.

## Path parameters

Dynamic segments use Rocket syntax:

```rust
#[put("/book/<id>")]
async fn update(path: Path<IdModel>, body: Body<BookModel>) -> Json<Value> { /* ... */ }
```

The macro turns `<id>` into an anonymous segment, passes the name to `Path<T>`, and writes `{id}` with `required: true` into the document.

## Complete examples

See `examples/restapi_demo.rs` for all five methods and `examples/response_demo.rs` for response definitions.
