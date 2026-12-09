# Models and Validation

The `JsonSchema` derive does two things:

1. Generates an OpenAPI JSON Schema for the type.
2. Generates a `validator::Validate` implementation for the same type.

A `#[validate(...)]` rule is written once and automatically applies to both the documented constraints and the runtime checks.

## Basic usage

```rust
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    /// Book name, 2 to 10 characters
    #[validate(length(min = 2, max = 10))]
    name: String,

    /// Author age
    #[validate(range(min = 1, max = 100))]
    age: i64,
}
```

Do not add `#[derive(Validate)]`: `JsonSchema` already generates the `Validate` impl, and deriving it again causes a conflict.

## Supported validation rules

Rules come from `validator` 0.21 and map to OpenAPI 3.1 constraints:

| Attribute | Meaning | OpenAPI field |
| --- | --- | --- |
| `#[validate(length(min = 2))]` | Minimum character count | `minLength` |
| `#[validate(length(max = 10))]` | Maximum character count | `maxLength` |
| `#[validate(range(min = 1))]` | Minimum numeric value | `minimum` |
| `#[validate(range(max = 100))]` | Maximum numeric value | `maximum` |
| `#[validate(regex(path = name_regex()))]` | Regular expression | `pattern` |

Multiple rules can be stacked on one field:

```rust
#[validate(length(min = 2, max = 10))]
#[validate(regex(path = name_regex()))]
name: String,
```

`length` counts Unicode characters: `"🙂🙂"` has length 2 and `"🙂"` has length 1.

Fields without `#[validate]` get no constraints. A model with no rules gets a no-op `Validate` impl, so any input passes.

## Descriptions and field names

- A `///` doc comment generates the schema `description`. A `//` comment has no effect.
- `#[serde(rename = "...")]` changes both the JSON field name and the OpenAPI parameter name.
- `#[serde(default)]` supplies a value when the field is missing.
- `#[serde(alias = "...")]` accepts an additional input name.

```rust
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct QueryModel {
    /// Optional alias
    #[serde(default, alias = "keyword")]
    name: String,
}
```

## File fields

`rocket::fs::TempFile<'_>` and `Vec<TempFile<'_>>` map to `type: string, format: binary` in the document; the runtime type is unchanged. Form models derive `FromForm`:

```rust
use rocket::form::FromForm;
use rocket::fs::TempFile;
use rocket_openapi::JsonSchema;

#[derive(Debug, FromForm, JsonSchema)]
struct UploadFileForm<'r> {
    file: TempFile<'r>,
    file_type: Option<String>,
}
```

See `examples/upload_file_demo.rs` for a complete upload example.

## Getting a schema manually

```rust
use rocket_openapi::schema::model_schema;

let schema = model_schema::<BookModel>();
assert_eq!(schema["properties"]["name"]["minLength"], 2);
```

## Validation failure responses

Every request guard calls `validate()` after deserialization and returns 422 on failure. The default error body matches Rocket's default catcher:

```json
{
  "error": {
    "code": 422,
    "reason": "Unprocessable Entity",
    "description": "..."
  }
}
```

If your application registers a custom 422 catcher, replace the documented error model:

```rust
use rocket_openapi::{OpenAPI, ValidationErrorModel};

fn api() -> OpenAPI {
    OpenAPI::new().validation_error_model::<ValidationErrorModel>()
}
```

You can also change the documented status code:

```rust
OpenAPI::new().validation_error_status("400")
```
