//! Tests for the OpenAPI document, index page and documentation UI routes.
//! Specification references are verified with a local `$ref` resolver check.

mod config;

use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::rest::{get, post};
use rocket_openapi::JsonSchema;
use rocket_openapi::{openapi, ExternalDocumentation, OpenAPI, ResponseDefinitions, Server, Tag};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct ErrorModel {
    code: i64,
    message: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct CustomErrorModel {
    #[serde(rename = "type")]
    error_type: String,
    loc: Vec<Value>,
    msg: String,
    input: Value,
    #[serde(default)]
    error: Option<ErrorModel>,
}

#[get("/book1", doc_ui = false)]
async fn get_book1() -> Json<Value> {
    Json(json!({}))
}

#[post(
    "/book2",
    summary = "Book2",
    description = "Book description",
    external_docs = json!({
        "url": "https://www.openapis.org/",
        "description": "Something great got better, get excited!"
    }),
    deprecated = false,
    security = json!([{"jwt": []}]),
    servers = json!([{"url": "https://www.openapis.org/", "description": "openapi"}]),
    tags = [Tag {
        name: "book".into(),
        description: Some("book description".into()),
        ..Default::default()
    }],
    responses = ResponseDefinitions::new().model::<ErrorModel>("422", "Unprocessable Entity")
)]
async fn get_book2() -> Json<Value> {
    Json(json!({}))
}

#[get("/api/book1", doc_ui = false)]
async fn get_api_book1() -> Json<Value> {
    Json(json!({}))
}

#[get(
    "/api/book2",
    external_docs = json!({"url": "https://www.openapis.org/"}),
    security = json!([{"jwt": []}]),
    tags = [Tag {
        name: "book".into(),
        description: Some("book description".into()),
        ..Default::default()
    }],
    responses = ResponseDefinitions::new().model::<ErrorModel>("422", "Unprocessable Entity")
)]
async fn get_api_book2() -> Json<Value> {
    Json(json!({}))
}

fn api() -> OpenAPI {
    OpenAPI::new()
        .servers([Server::new("https://www.openapis.org/").description("openapi")])
        .external_docs(ExternalDocumentation {
            url: "https://www.openapis.org/".into(),
            description: Some("Something great got better, get excited!".into()),
        })
        .with_spec(|spec| {
            spec.security = Some(serde_json::from_value(config::jwt()).expect("jwt config"));
        })
        .validation_error_model::<CustomErrorModel>()
}

#[openapi(api())]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![get_book1, get_book2, get_api_book1, get_api_book2])
}

fn resolve<'a>(document: &'a Value, reference: &str) -> Option<&'a Value> {
    let mut current = document;
    for segment in reference.strip_prefix("#/")?.split('/') {
        current = current.get(segment)?;
    }
    Some(current)
}

fn assert_refs_resolve(value: &Value, document: &Value) {
    match value {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref").and_then(Value::as_str) {
                assert!(
                    resolve(document, reference).is_some(),
                    "unresolved reference: {reference}"
                );
            }
            for nested in map.values() {
                assert_refs_resolve(nested, document);
            }
        }
        Value::Array(items) => {
            for nested in items {
                assert_refs_resolve(nested, document);
            }
        }
        _ => {}
    }
}

#[test]
fn test_openapi() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/openapi.json").dispatch();
    assert_eq!(response.status(), rocket::http::Status::Ok);
    let document = response.into_json::<Value>().expect("json document");

    assert_eq!(document["servers"][0]["url"], "https://www.openapis.org/");
    assert_eq!(document["security"], config::jwt());
    assert!(document["components"]["schemas"]["ValidationErrorModel"].is_null());
    assert!(document["components"]["schemas"]["CustomErrorModel"].is_object());

    assert!(document["paths"]["/book1"].is_null());
    assert!(document["paths"]["/api/book1"].is_null());
    let operation = &document["paths"]["/book2"]["post"];
    assert_eq!(operation["summary"], "Book2");
    assert_eq!(operation["description"], "Book description");
    assert_eq!(operation["deprecated"], false);
    assert_eq!(operation["security"], config::jwt());
    assert_eq!(operation["tags"][0], "book");
    assert_eq!(
        operation["responses"]["422"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ErrorModel"
    );
    assert_refs_resolve(&document, &document);
}

#[test]
fn test_openapi_index() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi").dispatch();
    assert_eq!(response.status(), rocket::http::Status::Ok);
    let body = response.into_string().expect("index html");
    assert!(body.contains("APIdoc"));
    // Centering rules for one or two orphan cards.
    assert!(body.contains(".box:last-child:nth-child(3n - 2)"));
    assert!(body.contains("grid-column-end: 5"));

    #[cfg(feature = "swagger")]
    {
        assert!(body.contains("/openapi/swagger"));
        assert!(body.contains("Swagger UI"));
        assert!(body.contains("clip-SW_TM-logo-on-dark"));
        assert!(body.contains("viewBox=\"0 0 100 100\""));
    }
    #[cfg(not(feature = "swagger"))]
    {
        assert!(!body.contains("/openapi/swagger"));
        assert!(!body.contains("viewBox=\"0 0 100 100\""));
    }

    #[cfg(feature = "redoc")]
    {
        assert!(body.contains("/openapi/redoc"));
        assert!(body.contains("ReDoc"));
        assert!(body.contains("fill=\"#505a6e\""));
        assert!(body.contains("viewBox=\"0 0 200 200\""));
    }
    #[cfg(not(feature = "redoc"))]
    {
        assert!(!body.contains("/openapi/redoc"));
        assert!(!body.contains("viewBox=\"0 0 200 200\""));
    }

    #[cfg(feature = "rapidoc")]
    {
        assert!(body.contains("/openapi/rapidoc"));
        assert!(body.contains("RapiDoc"));
        assert!(body.contains("viewBox=\"0 0 64 64\""));
    }
    #[cfg(not(feature = "rapidoc"))]
    assert!(!body.contains("/openapi/rapidoc"));

    #[cfg(feature = "rapipdf")]
    {
        assert!(body.contains("/openapi/rapipdf"));
        assert!(body.contains("RapiPDF"));
    }
    #[cfg(not(feature = "rapipdf"))]
    assert!(!body.contains("/openapi/rapipdf"));

    #[cfg(feature = "scalar")]
    {
        assert!(body.contains("/openapi/scalar"));
        assert!(body.contains("Scalar"));
        assert!(body.contains("viewBox=\"0 0 593 593\""));
    }
    #[cfg(not(feature = "scalar"))]
    assert!(!body.contains("/openapi/scalar"));

    #[cfg(feature = "elements")]
    {
        assert!(body.contains("/openapi/elements"));
        assert!(body.contains("Elements"));
        assert!(body.contains("viewBox=\"0 0 185.046 185.046\""));
    }
    #[cfg(not(feature = "elements"))]
    assert!(!body.contains("/openapi/elements"));

    #[cfg(feature = "explorer")]
    {
        assert!(body.contains("/openapi/explorer"));
        assert!(body.contains("Explorer"));
        assert!(body.contains("viewBox=\"0 0 263.32 454.9\""));
    }
    #[cfg(not(feature = "explorer"))]
    assert!(!body.contains("/openapi/explorer"));

    // SVG logos must scale proportionally instead of being clipped by a
    // height-only CSS rule.
    assert!(body.contains("height: 64px;"));
    assert!(body.contains("max-width: 64px;"));

    #[cfg(not(any(
        feature = "swagger",
        feature = "redoc",
        feature = "rapidoc",
        feature = "rapipdf",
        feature = "scalar",
        feature = "elements",
        feature = "explorer"
    )))]
    assert!(body.contains("Please enable at least one optional UI"));
}

#[test]
fn test_swagger_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/swagger").dispatch();

    #[cfg(feature = "swagger")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("swagger html");
        assert!(body.contains("/openapi/assets/swagger/swagger-ui.css"));
        assert!(body.contains("/openapi/assets/swagger/swagger-ui-bundle.js"));
        assert!(!body.contains("cdn.jsdelivr.net"));
    }
    #[cfg(not(feature = "swagger"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_redoc_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/redoc").dispatch();

    #[cfg(feature = "redoc")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("redoc html");
        assert!(body.contains("<script type=\"module\">"));
        assert!(body.contains("import { init }"));
        assert!(body.contains("/openapi/assets/redoc/redoc.standalone.js"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("\"/openapi/openapi.json\""));
        assert!(!body.contains("{{"));
    }
    #[cfg(not(feature = "redoc"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_rapidoc_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/rapidoc").dispatch();

    #[cfg(feature = "rapidoc")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("rapidoc html");
        assert!(body.contains("<rapi-doc"));
        assert!(body.contains("/openapi/assets/rapidoc/rapidoc-min.js"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("\"/openapi/openapi.json\""));
        assert!(!body.contains("__SPEC_URL__"));
    }
    #[cfg(not(feature = "rapidoc"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_rapipdf_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/rapipdf").dispatch();

    #[cfg(feature = "rapipdf")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("rapipdf html");
        assert!(body.contains("<rapi-pdf"));
        assert!(body.contains("/openapi/assets/rapipdf/rapipdf-min.js"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("\"/openapi/openapi.json\""));
        assert!(!body.contains("__SPEC_URL__"));
    }
    #[cfg(not(feature = "rapipdf"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_scalar_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/scalar").dispatch();

    #[cfg(feature = "scalar")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("scalar html");
        assert!(body.contains("id=\"api-reference\""));
        assert!(body.contains("/openapi/assets/scalar/standalone.js"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("data-url=\"/openapi/openapi.json\""));
        assert!(!body.contains("__SPEC_URL__"));
    }
    #[cfg(not(feature = "scalar"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_elements_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/elements").dispatch();

    #[cfg(feature = "elements")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("elements html");
        assert!(body.contains("<elements-api"));
        assert!(body.contains("/openapi/assets/elements/web-components.min.js"));
        assert!(body.contains("/openapi/assets/elements/styles.min.css"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("apiDescriptionUrl=\"/openapi/openapi.json\""));
        assert!(!body.contains("__SPEC_URL__"));
    }
    #[cfg(not(feature = "elements"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_explorer_route() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/explorer").dispatch();

    #[cfg(feature = "explorer")]
    {
        assert_eq!(response.status(), rocket::http::Status::Ok);
        let body = response.into_string().expect("explorer html");
        assert!(body.contains("<openapi-explorer"));
        assert!(body.contains("/openapi/assets/explorer/openapi-explorer.min.js"));
        assert!(body.contains("/openapi/assets/explorer/bootstrap.min.css"));
        assert!(!body.contains("cdn.jsdelivr.net"));
        assert!(body.contains("\"/openapi/openapi.json\""));
        assert!(!body.contains("__SPEC_URL__"));
    }
    #[cfg(not(feature = "explorer"))]
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[allow(dead_code)]
fn assert_offline_asset(client: &Client, ui: &str, file: &str) {
    let response = client.get(format!("/openapi/assets/{ui}/{file}")).dispatch();
    assert_eq!(response.status(), rocket::http::Status::Ok);
    let expected_type = if file.ends_with(".css") {
        "text/css"
    } else {
        "text/javascript"
    };
    assert!(
        response
            .headers()
            .get_one("Content-Type")
            .is_some_and(|value| value.starts_with(expected_type)),
        "asset {ui}/{file} must be served as {expected_type}"
    );
    let bytes = response.into_bytes().expect("asset bytes");
    assert!(bytes.len() > 100, "asset {ui}/{file} is empty");
}

#[allow(dead_code)]
fn assert_missing_asset(client: &Client, ui: &str, file: &str) {
    let response = client.get(format!("/openapi/assets/{ui}/{file}")).dispatch();
    assert_eq!(response.status(), rocket::http::Status::NotFound);
}

#[test]
fn test_offline_asset_routes() {
    let client = Client::tracked(app()).expect("launchable");

    #[cfg(feature = "swagger")]
    {
        assert_offline_asset(&client, "swagger", "swagger-ui.css");
        assert_offline_asset(&client, "swagger", "swagger-ui-bundle.js");
    }
    #[cfg(not(feature = "swagger"))]
    assert_missing_asset(&client, "swagger", "swagger-ui.css");

    #[cfg(feature = "redoc")]
    assert_offline_asset(&client, "redoc", "redoc.standalone.js");
    #[cfg(not(feature = "redoc"))]
    assert_missing_asset(&client, "redoc", "redoc.standalone.js");

    #[cfg(feature = "rapidoc")]
    assert_offline_asset(&client, "rapidoc", "rapidoc-min.js");
    #[cfg(not(feature = "rapidoc"))]
    assert_missing_asset(&client, "rapidoc", "rapidoc-min.js");

    #[cfg(feature = "rapipdf")]
    assert_offline_asset(&client, "rapipdf", "rapipdf-min.js");
    #[cfg(not(feature = "rapipdf"))]
    assert_missing_asset(&client, "rapipdf", "rapipdf-min.js");

    #[cfg(feature = "scalar")]
    assert_offline_asset(&client, "scalar", "standalone.js");
    #[cfg(not(feature = "scalar"))]
    assert_missing_asset(&client, "scalar", "standalone.js");

    #[cfg(feature = "elements")]
    {
        assert_offline_asset(&client, "elements", "web-components.min.js");
        assert_offline_asset(&client, "elements", "styles.min.css");
    }
    #[cfg(not(feature = "elements"))]
    assert_missing_asset(&client, "elements", "web-components.min.js");

    #[cfg(feature = "explorer")]
    {
        assert_offline_asset(&client, "explorer", "openapi-explorer.min.js");
        assert_offline_asset(&client, "explorer", "bootstrap.min.css");
        assert_offline_asset(&client, "explorer", "all.min.css");
        assert_offline_asset(&client, "explorer", "default.min.css");
    }
    #[cfg(not(feature = "explorer"))]
    assert_missing_asset(&client, "explorer", "openapi-explorer.min.js");
}
