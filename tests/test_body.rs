//! Tests for the `Body<T>` guard and JSON request body documentation.

use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Body;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;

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
    files: Vec<String>,
}

#[post("/book")]
async fn create_book(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![create_book])
}

#[test]
fn test_post() {
    let client = Client::tracked(app()).expect("launchable");
    let data = json!({ "name": "test", "files": ["file1", "file2"] }).to_string();
    let response = client.post("/book").header(ContentType::JSON).body(data).dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().expect("json body"),
        json!({
            "authors": null,
            "files": ["file1", "file2"],
            "name": "test",
        })
    );
}

#[test]
fn test_post_with_error_json() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .post("/book")
        .header(ContentType::JSON)
        .body(r#"{"aaa:111}"#)
        .dispatch();
    assert_eq!(response.status(), Status::UnprocessableEntity);
}
