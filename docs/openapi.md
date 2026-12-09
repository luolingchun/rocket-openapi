# OpenAPI Configuration

## Automatic collection

`#[openapi]` goes on the launch function (or a helper returning `Rocket<Build>`) and does three things:

1. Collects every operation registered by the method macros.
2. Stores the `OpenAPI` value in Rocket state.
3. Mounts the `/openapi` routes.

```rust
#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
```

Business routes are still mounted by you; documentation routes never need to be added manually.

## Custom configuration

`#[openapi(api())]` takes a function that returns an `OpenAPI` value:

```rust
use rocket_openapi::{Info, OpenAPI, Server, Tag};

fn api() -> OpenAPI {
    let info = Info {
        title: "Book API".into(),
        version: "1.0.0".into(),
        ..Default::default()
    };

    OpenAPI::new()
        .info(info)
        .tags([Tag::new("books").description("Book operations")])
        .servers([Server::new("https://api.example.com")])
}
```

The `api()` expression is called when the application is assembled, so it can read configuration or environment variables.

## OpenAPI methods

| Method | Effect |
| --- | --- |
| `OpenAPI::new()` | Creates the document and collects registered operations |
| `.info(Info)` | Sets the `info` object |
| `.tags(iter)` | Sets top-level `tags`; items may be strings or `Tag` |
| `.servers(iter)` | Sets document-level `servers` |
| `.external_docs(ExternalDocumentation)` | Sets top-level `externalDocs` |
| `.responses(ResponseDefinitions)` | Merges responses into every operation; route-level wins |
| `.validation_error_model::<T>()` | Replaces the schema `$ref` of the validation error response |
| `.validation_error_status("400")` | Changes the status code key of the documented error response |
| `.register_schema::<T>()` | Manually registers a schema |
| `.spec()` | Returns `&OpenApiSpec` |
| `.as_value()` | Returns `&serde_json::Value` |
| `.with_spec(|spec| ...)` | Modifies the underlying `OpenApiSpec` directly |

## Validation error response

Every operation gets an injected validation error response:

- Default status: `422`
- Default model: `ValidationErrorModel`, shaped like Rocket's default catcher

Replace the model when using a custom catcher:

```rust
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct MyError {
    message: String,
}

fn api() -> OpenAPI {
    OpenAPI::new()
        .validation_error_model::<MyError>()
        .validation_error_status("400")
}
```

`validation_error_status` changes only the documented status key; it does not change the runtime response.

## Manual registration

When an attribute macro cannot be used, use `OpenApiRegister`:

```rust
use rocket_openapi::{OpenAPI, OpenApiRegister};

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/", rocket::routes![get_book])
        .openapi(OpenAPI::new())
}
```

The lower-level equivalent:

```rust
use rocket_openapi::openapi_routes;

rocket::build()
    .manage(OpenAPI::new())
    .mount("/", openapi_routes!())
```

`openapi_routes!()` includes the index page, JSON document, enabled UI pages, and asset routes.

## Documentation routes

| Route | Content |
| --- | --- |
| `/openapi` | Index page |
| `/openapi/openapi.json` | OpenAPI 3.1 document |
| `/openapi/<ui>` | UI page for an enabled plugin |
| `/openapi/assets/<ui>/<path>` | Embedded JS/CSS |

Routes for disabled UIs do not exist and return 404. See [Documentation UIs](ui.md).
