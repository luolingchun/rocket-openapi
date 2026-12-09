//! Tests for repeated query parameters bound to a list.
//! The `/api` prefix is part of the route path.

use rocket::http::Status;
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Query;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    files: Vec<String>,
}

#[get("/book")]
async fn get_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[get("/api/book")]
async fn get_api_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![get_book, get_api_book])
}

#[test]
fn test_get_book() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/book?name=s&files=1&files=2").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().expect("json body"),
        json!({ "name": "s", "files": ["1", "2"] })
    );
}

#[test]
fn test_get_api_book() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/api/book?name=s&files=1&files=2").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().expect("json body"),
        json!({ "name": "s", "files": ["1", "2"] })
    );
}
