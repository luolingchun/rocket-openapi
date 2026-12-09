# API Reference

This page lists exact names and paths for human lookup or machine reading.

## Import paths

| Path | Contents |
| --- | --- |
| `rocket_openapi::openapi` | Attribute macro `#[openapi]` |
| `rocket_openapi::JsonSchema` | Derive macro |
| `rocket_openapi::Validate` | `Validate` trait re-exported from `validator` |
| `rocket_openapi::OpenAPI` | Document object |
| `rocket_openapi::OpenApiRegister` | Manual registration trait |
| `rocket_openapi::ResponseDefinitions` | Response definitions |
| `rocket_openapi::openapi_routes!()` | Documentation route collection |
| `rocket_openapi::rest::{get, post, put, patch, delete}` | Five method macros |
| `rocket_openapi::request::{Path, Query, Body, Form, Header, Cookie}` | Request guards |
| `rocket_openapi::schema::{JsonSchema, Validate, model_schema}` | Low-level schema interface |
| `rocket_openapi::{Info, Tag, Server, ExternalDocumentation}` | OpenAPI models re-exported at the root |
| `rocket_openapi::<ui>_ui` | UI page function; ui ∈ swagger/redoc/rapidoc/rapipdf/scalar/elements/explorer |

## Macros

```rust
#[get(path, name = "...", summary = "...", tags = [...], responses = ..., doc_ui = false)]
#[post(/* same arguments */)]
#[put(/* same arguments */)]
#[patch(/* same arguments */)]
#[delete(/* same arguments */)]

#[openapi]
#[openapi(api())]

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
```

`#[openapi]` goes above `#[launch]`; import `launch` from `rocket`.

## Method macro arguments

| Name | Value form |
| --- | --- |
| `name` | String literal |
| `summary` / `description` | String expression |
| `tags` | `IntoTag` iterator |
| `external_docs` | `ExternalDocumentation` |
| `operation_id` | String expression |
| `deprecated` | Boolean expression |
| `security` | Security requirement expression |
| `servers` | Server iterator |
| `responses` | `ResponseDefinitions` |
| `doc_ui` | `false` skips documentation |
| `query` | Type path |

Default operationId: `sanitize(name + path) + "_" + lowercase(method)`.

## OpenAPI builder

```rust
pub fn OpenAPI::new() -> Self
pub fn info(self, info: Info) -> Self
pub fn tags<I, T: Into<Tag>>(self, tags: I) -> Self
pub fn servers<I: IntoIterator<Item = Server>>(self, servers: I) -> Self
pub fn external_docs(self, docs: ExternalDocumentation) -> Self
pub fn responses(self, definitions: impl Into<ResponseDefinitions>) -> Self
pub fn validation_error_model<T: JsonSchema + 'static>(self) -> Self
pub fn validation_error_status(self, status: impl Into<String>) -> Self
pub fn register_schema<T: JsonSchema + 'static>(self) -> Self
pub fn spec(&self) -> &OpenApiSpec
pub fn as_value(&self) -> &serde_json::Value
pub fn with_spec<F>(self, f: F) -> Self
```

## ResponseDefinitions

```rust
ResponseDefinitions::new()
    .description(status, text)
    .model::<T>(status, text)
    .raw(status, json_value)
```

`status` is a string such as `"200"`.

## Validation rules

| Attribute | OpenAPI constraint |
| --- | --- |
| `#[validate(length(min = N))]` | `minLength: N` |
| `#[validate(length(max = N))]` | `maxLength: N` |
| `#[validate(range(min = N))]` | `minimum: N` |
| `#[validate(range(max = N))]` | `maximum: N` |
| `#[validate(regex(path = f()))]` | `pattern` |

`length` counts Unicode characters. A `///` doc comment generates `description`.

## Request guards

| Guard | Bounds | Documentation location |
| --- | --- | --- |
| `Query<T>` | `Deserialize + Validate` | Query parameters |
| `Path<T>` | `Deserialize + Validate` | Path parameters (required) |
| `Body<T>` | `Deserialize + Validate` | requestBody |
| `Form<T>` | `FromForm + Validate` | multipart/form-data |
| `Header<T>` | `Deserialize + Validate` | Header parameters |
| `Cookie<T>` | `Deserialize + Validate` | Cookie parameters |
| `&Request` | — | None |

Access the model with `guard.0` (`form.0.into_inner()` for `Form`).

Validation failure returns 422 with this default body:

```json
{"error": {"code": 422, "reason": "Unprocessable Entity", "description": "..."}}
```

## Routes

| Route | Condition |
| --- | --- |
| `/openapi` | Always |
| `/openapi/openapi.json` | Always |
| `/openapi/swagger` | Feature `swagger` |
| `/openapi/redoc` | Feature `redoc` |
| `/openapi/rapidoc` | Feature `rapidoc` |
| `/openapi/rapipdf` | Feature `rapipdf` |
| `/openapi/scalar` | Feature `scalar` |
| `/openapi/elements` | Feature `elements` |
| `/openapi/explorer` | Feature `explorer` |
| `/openapi/assets/<ui>/<path>` | Matching UI feature |

## Dependency versions

| Dependency | Version |
| --- | --- |
| `rocket` | 0.5.4 |
| `schemars` | 1.2 |
| `validator` | 0.21 |
| OpenAPI | 3.1 |

Users must declare `schemars` and `validator` directly because the derive generates code referencing `::schemars` and `::validator`.

## Common issues

| Problem | Fix |
| --- | --- |
| `Validate` derive not found | Do not derive it manually; use `JsonSchema` |
| Field has no description | Use `///`, not `//` |
| Parameter does not return 422 | Add `#[validate]` and use a library guard |
| UI route returns 404 | Check the enabled features |
| Assets return 404 | Redeploy the rebuilt binary; assets are embedded |
