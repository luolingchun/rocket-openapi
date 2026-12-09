//! OpenAPI 3.1 documentation support for Rocket.
//!
//! `#[get]` keeps a Rocket route and its OpenAPI operation
//! definition in one place. Its named arguments collect the same metadata
//! as the runtime `OpenAPI::get` API:
//!
//! ```ignore
//! use rocket::serde::json::{Json, Value};
//! use rocket_openapi::rest::get;
//! use rocket_openapi::JsonSchema;
//!
//! #[derive(Debug, Serialize, Deserialize, JsonSchema)]
//! struct BookModel { /* ... */ }
//!
//! #[get("/book", summary = "Get a book", tags = ["books"])]
//! async fn get_book(query: Query<BookModel>) -> Json<Value> { /* ... */ }
//! ```
//!
//! `#[derive(JsonSchema)]` generates both the OpenAPI schema and a
//! `validator::Validate` impl from the same `#[validate(...)]` rules. Plain
//! guards such as `Query<T>` / `Body<T>` deserialize and validate in one step,
//! rejecting invalid input with 422. Generated 422 responses document Rocket's
//! default catcher JSON shape; `validation_error_model::<T>()` replaces it when
//! a custom catcher emits a different error model.
//!
//! `OpenAPI::new().info(...)` collects every registered operation
//! automatically; callers do not need to manage registration themselves.
//! `#[openapi]` wraps the launch function and registers the document on
//! Rocket, so the application only mounts its own routes:
//!
//! ```ignore
//! #[openapi]
//! #[launch]
//! fn rocket() -> _ {
//!     rocket::build().mount("/", rocket::routes![get_book])
//! }
//! ```

pub mod models;
mod openapi;
#[path = "request.rs"]
mod request_impl;
mod shcema;
mod templates;
mod utils;

use rocket::serde::json::{Json, Value};

#[doc(hidden)]
pub use inventory;
pub use models::*;
#[doc(hidden)]
pub use openapi::set_operation_field;
#[doc(hidden)]
pub use openapi::set_responses;
pub use openapi::{openapi_json, OpenAPI, OpenApiRegister, ResponseDefinitions};
#[doc(hidden)]
pub use openapi::{NoForm, OperationCollectors, Registrar, WithForm};
#[doc(hidden)]
pub use request_impl::PathTemplate;
#[cfg(feature = "elements")]
pub use rocket_openapi_elements::elements_ui;
#[cfg(feature = "explorer")]
pub use rocket_openapi_explorer::explorer_ui;
#[cfg(feature = "rapidoc")]
pub use rocket_openapi_rapidoc::rapidoc_ui;
#[cfg(feature = "rapipdf")]
pub use rocket_openapi_rapipdf::rapipdf_ui;
#[cfg(feature = "redoc")]
pub use rocket_openapi_redoc::redoc_ui;
pub use rocket_openapi_rest::{openapi, JsonSchema};
#[cfg(feature = "scalar")]
pub use rocket_openapi_scalar::scalar_ui;
#[cfg(feature = "swagger")]
pub use rocket_openapi_swagger::swagger_ui;
#[doc(hidden)]
pub use shcema::BinaryFiles;
pub use validator::Validate;

/// HTTP method macros that register a Rocket route and its OpenAPI operation.
pub mod rest {
    pub use rocket_openapi_rest::{delete, get, patch, post, put};
}

/// Request guards accepted by the method macros.
///
/// Each guard deserializes its model, runs `validator::Validate` (emitted by
/// the `JsonSchema` derive) and returns 422 when validation fails.
pub mod request {
    pub use crate::request_impl::{Body, Cookie, Form, Header, Path, Query};
}

/// OpenAPI schema derive and schema helpers.
///
/// Request models use `JsonSchema` from the crate root; it also emits the
/// `Validate` impl. This module keeps the derive and `model_schema` available
/// for manual use.
pub mod schema {
    pub use crate::utils::model_schema;
    pub use rocket_openapi_rest::JsonSchema;
    pub use validator::Validate;
}

/// Mounts the OpenAPI index page, JSON document and enabled documentation UIs.
///
/// Routes:
/// - `/openapi` - index page listing the enabled UIs
/// - `/openapi/openapi.json` - serves the OpenAPI specification as JSON
/// - `/openapi/swagger` - serves the Swagger UI when `swagger` is enabled
/// - `/openapi/redoc` - serves ReDoc when `redoc` is enabled
/// - `/openapi/rapidoc` - serves RapiDoc when `rapidoc` is enabled
/// - `/openapi/rapipdf` - serves RapiPDF when `rapipdf` is enabled
/// - `/openapi/scalar` - serves Scalar when `scalar` is enabled
/// - `/openapi/elements` - serves Elements when `elements` is enabled
/// - `/openapi/explorer` - serves Explorer when `explorer` is enabled
/// - `/openapi/assets/<ui>/<path>` - offline JS/CSS assets of an enabled UI
///
/// # Example
/// ```rust
/// use rocket_openapi::openapi_routes;
///
/// let _rocket = rocket::build()
///     .mount("/", openapi_routes!());
/// // ... other routes
/// ```
#[macro_export]
macro_rules! openapi_routes {
    () => {
        $crate::__openapi_routes()
    };
}

/// Route collection behind [`openapi_routes!`].
#[doc(hidden)]
pub fn __openapi_routes() -> Vec<rocket::Route> {
    #[allow(unused_mut)]
    let mut routes = rocket::routes![openapi_index, openapi_handler, openapi_asset];
    #[cfg(feature = "swagger")]
    routes.extend(rocket::routes![swagger]);
    #[cfg(feature = "redoc")]
    routes.extend(rocket::routes![redoc]);
    #[cfg(feature = "rapidoc")]
    routes.extend(rocket::routes![rapidoc]);
    #[cfg(feature = "rapipdf")]
    routes.extend(rocket::routes![rapipdf]);
    #[cfg(feature = "scalar")]
    routes.extend(rocket::routes![scalar]);
    #[cfg(feature = "elements")]
    routes.extend(rocket::routes![elements]);
    #[cfg(feature = "explorer")]
    routes.extend(rocket::routes![explorer]);
    routes
}

/// Rocket handler serving the documentation index page.
#[rocket::get("/openapi")]
pub fn openapi_index() -> rocket::response::content::RawHtml<String> {
    rocket::response::content::RawHtml(templates::openapi_index_html())
}

/// Rocket handler exposing the generated document as JSON.
#[rocket::get("/openapi/openapi.json")]
pub fn openapi_handler(doc: &rocket::State<OpenAPI>) -> Json<Value> {
    openapi_json(doc)
}

/// Rocket handler serving the JS/CSS assets embedded into the binary.
///
/// Assets are compiled in with `include_bytes!`, so no files need to be shipped
/// alongside the executable. The `Content-Type` is derived from the file name
/// so browsers accept them as stylesheets or module scripts.
#[rocket::get("/openapi/assets/<ui>/<path..>")]
pub fn openapi_asset(ui: &str, path: std::path::PathBuf) -> Option<(rocket::http::ContentType, Vec<u8>)> {
    let name = path.to_str()?;
    let asset: &'static [u8] = match ui {
        #[cfg(feature = "swagger")]
        "swagger" => rocket_openapi_swagger::asset(name),
        #[cfg(feature = "redoc")]
        "redoc" => rocket_openapi_redoc::asset(name),
        #[cfg(feature = "rapidoc")]
        "rapidoc" => rocket_openapi_rapidoc::asset(name),
        #[cfg(feature = "rapipdf")]
        "rapipdf" => rocket_openapi_rapipdf::asset(name),
        #[cfg(feature = "scalar")]
        "scalar" => rocket_openapi_scalar::asset(name),
        #[cfg(feature = "elements")]
        "elements" => rocket_openapi_elements::asset(name),
        #[cfg(feature = "explorer")]
        "explorer" => rocket_openapi_explorer::asset(name),
        _ => None,
    }?;
    let content_type = if name.ends_with(".css") {
        rocket::http::ContentType::CSS
    } else {
        rocket::http::ContentType::JavaScript
    };
    Some((content_type, asset.to_vec()))
}

/// Rocket handler serving the Swagger UI.
#[cfg(feature = "swagger")]
#[rocket::get("/openapi/swagger")]
pub fn swagger() -> rocket::response::content::RawHtml<String> {
    swagger_ui("/openapi/openapi.json")
}

/// Rocket handler serving ReDoc.
#[cfg(feature = "redoc")]
#[rocket::get("/openapi/redoc")]
pub fn redoc() -> rocket::response::content::RawHtml<String> {
    redoc_ui("/openapi/openapi.json")
}

/// Rocket handler serving RapiDoc.
#[cfg(feature = "rapidoc")]
#[rocket::get("/openapi/rapidoc")]
pub fn rapidoc() -> rocket::response::content::RawHtml<String> {
    rapidoc_ui("/openapi/openapi.json")
}

/// Rocket handler serving RapiPDF.
#[cfg(feature = "rapipdf")]
#[rocket::get("/openapi/rapipdf")]
pub fn rapipdf() -> rocket::response::content::RawHtml<String> {
    rapipdf_ui("/openapi/openapi.json")
}

/// Rocket handler serving Scalar.
#[cfg(feature = "scalar")]
#[rocket::get("/openapi/scalar")]
pub fn scalar() -> rocket::response::content::RawHtml<String> {
    scalar_ui("/openapi/openapi.json")
}

/// Rocket handler serving Stoplight Elements.
#[cfg(feature = "elements")]
#[rocket::get("/openapi/elements")]
pub fn elements() -> rocket::response::content::RawHtml<String> {
    elements_ui("/openapi/openapi.json")
}

/// Rocket handler serving OpenAPI Explorer.
#[cfg(feature = "explorer")]
#[rocket::get("/openapi/explorer")]
pub fn explorer() -> rocket::response::content::RawHtml<String> {
    explorer_ui("/openapi/openapi.json")
}
