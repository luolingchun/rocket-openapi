//! Tests for custom response definitions.

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::request::Body;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;
use rocket_openapi::{openapi, OpenAPI, ResponseDefinitions};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct AuthorModel {
    name: String,
    age: i64,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    #[serde(default)]
    authors: Option<Vec<AuthorModel>>,
}

fn custom_ok() -> Value {
    json!({
        "description": "Custom OK",
        "content": {
            "application/custom+json": {
                "schema": { "$ref": "#/components/schemas/BookModel" }
            }
        }
    })
}

#[post("/book1")]
async fn response1(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post("/book2", responses = ResponseDefinitions::new().model::<BookModel>("200", "OK"))]
async fn response2(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post(
    "/book3",
    responses = ResponseDefinitions::new().raw("200", custom_ok()).raw("204", json!({}))
)]
async fn response3(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post(
    "/api/book4",
    responses = ResponseDefinitions::new().description("200", "API OK")
)]
async fn response4(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post("/api/book5", responses = ResponseDefinitions::new().model::<BookModel>("200", "OK"))]
async fn response5(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post("/api/book6", responses = ResponseDefinitions::new().raw("200", custom_ok()))]
async fn response6(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

fn api() -> OpenAPI {
    OpenAPI::new()
        .responses(ResponseDefinitions::new().description("200", "OK"))
        .register_schema::<BookModel>()
}

#[openapi(api())]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount(
        "/",
        rocket::routes![response1, response2, response3, response4, response5, response6],
    )
}

#[test]
fn test_response() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/openapi.json").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let document = response.into_json::<Value>().expect("json document");

    assert_eq!(
        document["paths"]["/book1"]["post"]["responses"]["200"]["description"],
        "OK"
    );
    assert!(document["paths"]["/book2"]["post"]["responses"]["200"]["content"]["application/json"].is_object());
    assert!(document["paths"]["/book3"]["post"]["responses"]["200"]["content"]["application/custom+json"].is_object());
    assert_eq!(
        document["paths"]["/api/book4"]["post"]["responses"]["200"]["description"],
        "API OK"
    );
    assert!(document["paths"]["/api/book5"]["post"]["responses"]["200"]["content"]["application/json"].is_object());
    assert!(
        document["paths"]["/api/book6"]["post"]["responses"]["200"]["content"]["application/custom+json"].is_object()
    );
}

#[test]
fn test() {
    let client = Client::tracked(app()).expect("launchable");
    let data = json!({ "name": "bob", "age": 3 }).to_string();
    for path in ["/book1", "/book2", "/book3", "/api/book4", "/api/book5", "/api/book6"] {
        let response = client
            .post(path)
            .header(ContentType::JSON)
            .body(data.clone())
            .dispatch();
        assert_eq!(response.status(), Status::Ok, "path: {path}");
    }
}
