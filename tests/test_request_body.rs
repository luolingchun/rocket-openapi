//! Tests for JSON request body handling.

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Body;
use rocket_openapi::rest::post;
use rocket_openapi::schema::model_schema;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct JsonModel {
    name: String,
    age: i64,
}

fn custom_json_body() -> Value {
    json!({
        "description": "The json request body",
        "content": {
            "application/custom+json": { "schema": model_schema::<JsonModel>() }
        }
    })
}

fn multi_body() -> Value {
    json!({
        "description": "The multi request body",
        "content": {
            "text/plain": { "schema": { "type": "string" } },
            "text/html": { "schema": { "type": "string" } },
            "image/png": { "schema": { "type": "string", "format": "binary" } }
        }
    })
}

#[post("/json", request_body = custom_json_body())]
async fn post_json(body: Body<JsonModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post("/text", request_body = multi_body())]
async fn post_text() -> Json<Value> {
    Json(json!({ "message": "Hello World" }))
}

#[post("/api/json", request_body = custom_json_body())]
async fn post_api_json() -> Json<Value> {
    Json(json!({ "message": "Hello World1" }))
}

#[post("/api/text", request_body = multi_body())]
async fn post_api_text() -> Json<Value> {
    Json(json!({ "message": "Hello World" }))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![post_json, post_text, post_api_json, post_api_text])
}

#[test]
fn test_get_api_book() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/openapi.json").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let data = response.into_json::<Value>().expect("json document");
    assert_eq!(
        data["paths"]["/json"]["post"]["requestBody"]["content"]
            .as_object()
            .expect("content")
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["application/custom+json"]
    );
    assert_eq!(
        data["paths"]["/text"]["post"]["requestBody"]["content"]
            .as_object()
            .expect("content")
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["image/png", "text/html", "text/plain"]
    );
}

#[test]
fn test() {
    let client = Client::tracked(app()).expect("launchable");
    let data = json!({ "name": "bob", "age": 3 }).to_string();
    assert_eq!(
        client
            .post("/json")
            .header(ContentType::JSON)
            .body(data.clone())
            .dispatch()
            .status(),
        Status::Ok
    );
    assert_eq!(client.post("/text").dispatch().status(), Status::Ok);
    assert_eq!(
        client
            .post("/api/json")
            .header(ContentType::JSON)
            .body(data)
            .dispatch()
            .status(),
        Status::Ok
    );
    assert_eq!(client.post("/api/text").dispatch().status(), Status::Ok);
}
