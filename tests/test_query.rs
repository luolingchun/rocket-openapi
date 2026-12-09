//! Tests for the `Query<T>` guard and query parameter documentation.

use std::collections::HashMap;

use rocket::http::Status;
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::request::Query;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;
use rocket_openapi::{Contact, ExternalDocumentation, Info, License, OpenAPI, Operation, Server, Tag};

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct AuthorModel {
    name: String,
    age: i64,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    /// Name
    name: String,
    files: Vec<String>,
    #[serde(default)]
    optional_list: Option<Vec<String>>,
    #[serde(default)]
    null: Option<Value>,
    // The alias is accepted on input, but serialization uses the field name.
    #[serde(default, alias = "alias")]
    #[schemars(rename = "alias")]
    alias_name: String,
    #[serde(default)]
    alias_list: Vec<String>,
    #[serde(flatten)]
    extra: HashMap<String, String>,
}

/// A transparent wrapper over `BookModel`, used to verify that aliased
/// parameters behave the same through a newtype.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
struct BookTransparent(BookModel);

fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount(
        "/",
        rocket::routes![get_book, get_book_transparent, get_book_full, get_book_hidden,],
    )
}

#[get("/book", summary = "Get a book", tags = ["books"])]
async fn get_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[get("/book/transparent")]
async fn get_book_transparent(query: Query<BookTransparent>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[get(
    "/book/full",
    name = "full_book",
    summary = "Full options",
    description = "All get options",
    external_docs = json!({"url": "https://example.com", "description": "docs"}),
    operation_id = "full_book_id",
    deprecated = true,
    security = json!([{"api_key": []}]),
    servers = json!([{"url": "https://api.example.com"}]),
    responses = json!({"200": {"description": "OK"}})
)]
async fn get_book_full() -> &'static str {
    "ok"
}

#[get("/book/hidden", doc_ui = false)]
async fn get_book_hidden() -> &'static str {
    "hidden"
}

#[test]
fn test_get() {
    let client = Client::tracked(app()).unwrap();
    let response = client
        .get("/book?name=test&files=file1&files=file2&alias=alias&alias_list=a&alias_list=b&extra=extra")
        .dispatch();

    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().unwrap(),
        json!({
            "alias_list": ["a", "b"],
            "alias_name": "alias",
            "extra": "extra",
            "files": ["file1", "file2"],
            "name": "test",
            "null": null,
            "optional_list": null,
        })
    );
}

#[test]
fn test_get_transparent() {
    let client = Client::tracked(app()).unwrap();
    let response = client
        .get(concat!(
            "/book/transparent?name=test&files=file1&files=file2",
            "&alias=alias&alias_list=a&alias_list=b&extra=extra"
        ))
        .dispatch();

    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().unwrap(),
        json!({
            "alias_list": ["a", "b"],
            "alias_name": "alias",
            "extra": "extra",
            "files": ["file1", "file2"],
            "name": "test",
            "null": null,
            "optional_list": null,
        })
    );
}

#[test]
fn test_post_with_non_strict() {
    let client = Client::tracked(app()).unwrap();
    let response = client
        .get("/book?name=123&files=file1&files=123&alias=alias&alias_list=a&alias_list=1")
        .dispatch();

    assert_eq!(response.status(), Status::Ok);
}

#[test]
fn test_get_openapi_spec() {
    let info = Info {
        title: "Query API".into(),
        version: "1.0.0".into(),
        ..Default::default()
    };
    let api = OpenAPI::new().info(info);
    let doc = api.as_value();

    let operation = &doc["paths"]["/book"]["get"];
    assert_eq!(operation["operationId"], "get_book_book_get");
    assert_eq!(operation["summary"], "Get a book");
    assert_eq!(operation["tags"][0], "books");
    assert!(operation["responses"]["422"].is_object());

    // The injected 422 response must reference a registered component schema.
    let validation_ref = &operation["responses"]["422"]["content"]["application/json"]["schema"]["$ref"];
    assert_eq!(validation_ref, "#/components/schemas/ValidationErrorModel");
    let validation_schema = &doc["components"]["schemas"]["ValidationErrorModel"];
    assert_eq!(validation_schema["type"], "object");
    assert!(validation_schema["properties"]["error"]["properties"]["code"].is_object());
    assert!(validation_schema["properties"]["error"]["properties"]["reason"].is_object());
    assert!(validation_schema["properties"]["error"]["properties"]["description"].is_object());

    let parameters = operation["parameters"].as_array().unwrap();
    let find = |name: &str| parameters.iter().find(|item| item["name"] == name).unwrap();

    assert_eq!(find("name")["in"], "query");
    assert_eq!(find("name")["required"], true);
    assert_eq!(find("name")["description"], "Name");
    assert_eq!(find("files")["schema"]["type"], "array");
    assert_eq!(find("alias")["required"], false);
    assert_eq!(find("alias_list")["in"], "query");
    assert_eq!(find("optional_list")["required"], false);

    let full = &doc["paths"]["/book/full"]["get"];
    assert_eq!(full["operationId"], "full_book_id");
    assert_eq!(full["summary"], "Full options");
    assert_eq!(full["description"], "All get options");
    assert_eq!(full["deprecated"], true);
    assert_eq!(full["externalDocs"]["url"], "https://example.com");
    assert_eq!(full["security"][0]["api_key"], json!([]));
    assert_eq!(full["servers"][0]["url"], "https://api.example.com");
    assert_eq!(full["responses"]["200"]["description"], "OK");

    assert!(doc["paths"]["/book/hidden"].is_null());
}

#[test]
fn test_runtime_get_and_typed_tags() {
    let info = Info {
        title: "Runtime API".into(),
        version: "1.0.0".into(),
        ..Default::default()
    };
    let mut api = OpenAPI::new().info(info);

    // Register an operation at runtime, with the query model supplied
    // explicitly and the operation expressed as the document model itself.
    api.get::<BookModel, _, _>(
        "/runtime/book",
        "",
        Operation {
            summary: Some("Runtime book".into()),
            ..Default::default()
        },
        [
            Tag {
                name: "books".into(),
                description: Some("Everything about books".into()),
                ..Default::default()
            },
            Tag {
                name: "shared".into(),
                description: Some("Shared tag".into()),
                ..Default::default()
            },
        ],
    );

    // A second operation reusing a tag name must not duplicate the definition.
    api.get::<(), _, _>(
        "/runtime/health",
        "",
        Operation {
            summary: Some("Health check".into()),
            ..Default::default()
        },
        [Tag {
            name: "shared".into(),
            description: Some("Shared tag".into()),
            ..Default::default()
        }],
    );

    let doc = api.as_value();
    let book = &doc["paths"]["/runtime/book"]["get"];
    assert_eq!(book["summary"], "Runtime book");
    // Operation id is built from the route name and path.
    assert_eq!(book["operationId"], "_runtime_book_get");
    assert_eq!(book["tags"][0], "books");
    assert_eq!(book["tags"][1], "shared");
    // Query parameters are collected through the same path as the macro.
    assert_eq!(book["parameters"][0]["in"], "query");

    let health = &doc["paths"]["/runtime/health"]["get"];
    assert_eq!(health["tags"][0], "shared");
    assert_eq!(health["operationId"], "_runtime_health_get");

    let tags = doc["tags"].as_array().unwrap();
    assert_eq!(tags.len(), 2);
    let by_name = |name: &str| tags.iter().find(|t| t["name"] == name).unwrap();
    assert_eq!(by_name("books")["description"], "Everything about books");
    assert_eq!(by_name("shared")["description"], "Shared tag");
}

#[test]
fn test_builder_fields() {
    let contact = Contact {
        name: Some("Support".to_string()),
        ..Default::default()
    };
    let license = License {
        name: "MIT".to_string(),
        ..Default::default()
    };

    let info = Info {
        title: "Builder API".into(),
        version: "2.0.0".into(),
        summary: Some("Short summary".into()),
        description: Some("Long description".into()),
        terms_of_service: Some("https://example.com/terms".into()),
        contact: Some(contact),
        license: Some(license),
    };

    let api = OpenAPI::new().info(info).tags(vec![Tag {
        name: "builder".into(),
        description: Some("Builder tests".into()),
        ..Default::default()
    }]);

    let doc = api.as_value();
    assert_eq!(doc["openapi"], "3.1.0");
    assert_eq!(doc["info"]["title"], "Builder API");
    assert_eq!(doc["info"]["version"], "2.0.0");
    assert_eq!(doc["info"]["summary"], "Short summary");
    assert_eq!(doc["info"]["description"], "Long description");
    assert_eq!(doc["info"]["termsOfService"], "https://example.com/terms");
    assert_eq!(doc["info"]["contact"]["name"], "Support");
    assert_eq!(doc["info"]["license"]["name"], "MIT");
    assert_eq!(doc["tags"][0]["name"], "builder");
    assert_eq!(doc["tags"][0]["description"], "Builder tests");

    // Fields not exposed by the constructors stay reachable through `with_spec`.
    let api = api.with_spec(|spec| {
        spec.servers = Some(vec![Server::new("https://api.example.com").description("Prod")]);
        spec.security = Some(vec![std::collections::BTreeMap::from([(
            "api_key".to_string(),
            vec![],
        )])]);
        spec.external_docs = Some(ExternalDocumentation {
            url: "https://example.com/docs".to_string(),
            ..Default::default()
        });
    });
    let doc = api.as_value();
    assert_eq!(doc["servers"][0]["url"], "https://api.example.com");
    assert_eq!(doc["servers"][0]["description"], "Prod");
    assert_eq!(doc["security"][0]["api_key"], json!([]));
    assert_eq!(doc["externalDocs"]["url"], "https://example.com/docs");
}
