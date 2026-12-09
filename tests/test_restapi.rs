//! End-to-end tests for the REST API.
//!
//! Covers the five HTTP method macros and the three parameter guards
//! (`Query<T>`, `Path<T>`, `Body<T>`).

use rocket::http::{ContentType, Method, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::request::{Body, Path, Query};
use rocket_openapi::rest::{delete, get, patch, post, put};
use rocket_openapi::JsonSchema;
use rocket_openapi::{openapi, OpenAPI};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct IdModel {
    id: i64,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    age: i64,
}

#[get("/book", summary = "Get a book", tags = ["books"])]
async fn get_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[post("/book", summary = "Create a book", tags = ["books"])]
async fn create_book(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[put("/book/<id>", summary = "Update a book", tags = ["books"])]
async fn update_book(path: Path<IdModel>, body: Body<BookModel>) -> Json<Value> {
    Json(json!({
        "id": path.0.id,
        "name": body.0.name,
        "age": body.0.age,
    }))
}

#[patch("/book/<id>", summary = "Patch a book", tags = ["books"])]
async fn patch_book(path: Path<IdModel>, body: Body<BookModel>) -> Json<Value> {
    Json(json!({
        "id": path.0.id,
        "name": body.0.name,
        "age": body.0.age,
    }))
}

#[delete("/book/<id>", summary = "Delete a book", tags = ["books"])]
async fn delete_book(path: Path<IdModel>) -> Json<Value> {
    Json(json!({ "id": path.0.id }))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount(
        "/",
        rocket::routes![get_book, create_book, update_book, patch_book, delete_book],
    )
}

#[test]
fn test_get() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/book?name=s&age=3").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["name"], "s");
    assert_eq!(value["age"], 3);
}

#[test]
fn test_post() {
    let client = Client::tracked(app()).expect("launchable");
    let data = json!({ "name": "test", "age": 1 }).to_string();
    let response = client.post("/book").header(ContentType::JSON).body(data).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["name"], "test");
    assert_eq!(value["age"], 1);
}

#[test]
fn test_put_and_patch() {
    let client = Client::tracked(app()).expect("launchable");
    let data = json!({ "name": "test", "age": 1 }).to_string();

    let response = client
        .req(Method::Put, "/book/7")
        .header(ContentType::JSON)
        .body(data.clone())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["id"], 7);
    assert_eq!(value["name"], "test");

    let response = client
        .req(Method::Patch, "/book/8")
        .header(ContentType::JSON)
        .body(data)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["id"], 8);
}

#[test]
fn test_delete() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.req(Method::Delete, "/book/9").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["id"], 9);
}

#[test]
fn test_openapi_document() {
    let api = OpenAPI::new();
    let doc = api.as_value();

    // Each method lands on its own PathItem key.
    let book = &doc["paths"]["/book"];
    assert_eq!(book["get"]["summary"], "Get a book");
    assert_eq!(book["post"]["summary"], "Create a book");
    assert!(book["get"]["parameters"].is_array());
    assert_eq!(book["get"]["parameters"][0]["in"], "query");
    assert!(book["post"]["requestBody"].is_object());
    assert_eq!(
        book["post"]["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/BookModel"
    );

    let book_id = &doc["paths"]["/book/{id}"];
    assert_eq!(book_id["put"]["summary"], "Update a book");
    assert_eq!(book_id["patch"]["summary"], "Patch a book");
    assert_eq!(book_id["delete"]["summary"], "Delete a book");
    let delete_params = &book_id["delete"]["parameters"];
    assert_eq!(delete_params[0]["name"], "id");
    assert_eq!(delete_params[0]["in"], "path");

    // Body model schema is registered in components.
    assert!(doc["components"]["schemas"]["BookModel"].is_object());
}
