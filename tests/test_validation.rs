//! `validator` field constraints drive both the OpenAPI document and runtime
//! validation. The `JsonSchema` derive emits the `Validate` impl, so every
//! guard checks its model after deserialization and rejects invalid input
//! with 422.

use rocket::form::FromForm;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::{Body, Form, Query};
use rocket_openapi::rest::{get, post};
use rocket_openapi::schema::model_schema;
use rocket_openapi::JsonSchema;

fn name_regex() -> regex::Regex {
    regex::Regex::new("^[a-z]+$").expect("valid regex")
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    #[validate(length(min = 2, max = 10))]
    #[validate(regex(path = name_regex()))]
    name: String,
    #[validate(range(min = 1, max = 100))]
    age: i64,
}

#[derive(Debug, FromForm, JsonSchema)]
struct BookForm {
    #[validate(length(min = 2, max = 10))]
    name: String,
    #[validate(range(min = 1, max = 100))]
    age: i64,
}

// No field rules: the derive emits a no-op `Validate` impl, so any input is
// accepted.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct PlainModel {
    name: String,
    age: i64,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct UnicodeModel {
    #[validate(length(min = 2))]
    name: String,
}

#[post("/book")]
async fn create_book(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[get("/book")]
async fn query_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[post("/form")]
async fn create_form(form: Form<BookForm>) -> Json<Value> {
    Json(json!({ "name": form.0.name.clone(), "age": form.0.age }))
}

#[post("/plain")]
async fn create_plain(body: Body<PlainModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[post("/unicode")]
async fn create_unicode(body: Body<UnicodeModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount(
        "/",
        rocket::routes![create_book, query_book, create_form, create_plain, create_unicode],
    )
}

#[test]
fn test_body_validation() {
    let client = Client::tracked(app()).expect("launchable");
    let ok = json!({ "name": "abc", "age": 5 }).to_string();
    let response = client.post("/book").header(ContentType::JSON).body(ok).dispatch();
    assert_eq!(response.status(), Status::Ok);

    for bad in [
        json!({ "name": "a", "age": 5 }),
        json!({ "name": "ABC", "age": 5 }),
        json!({ "name": "abc", "age": 0 }),
        json!({ "name": "abc", "age": 101 }),
    ] {
        let response = client
            .post("/book")
            .header(ContentType::JSON)
            .body(bad.to_string())
            .dispatch();
        assert_eq!(response.status(), Status::UnprocessableEntity);
    }
}

#[test]
fn test_query_validation() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/book?name=abc&age=5").dispatch();
    assert_eq!(response.status(), Status::Ok);

    let response = client.get("/book?name=a&age=5").dispatch();
    assert_eq!(response.status(), Status::UnprocessableEntity);

    let response = client.get("/book?name=abc&age=999").dispatch();
    assert_eq!(response.status(), Status::UnprocessableEntity);
}

#[test]
fn test_form_validation() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .post("/form")
        .header(ContentType::Form)
        .body("name=abc&age=5")
        .dispatch();
    assert_eq!(response.status(), Status::Ok);

    let response = client
        .post("/form")
        .header(ContentType::Form)
        .body("name=a&age=5")
        .dispatch();
    assert_eq!(response.status(), Status::UnprocessableEntity);

    let response = client
        .post("/form")
        .header(ContentType::Form)
        .body("name=abc&age=0")
        .dispatch();
    assert_eq!(response.status(), Status::UnprocessableEntity);
}

#[test]
fn test_model_without_validate_is_unchanged() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .post("/plain")
        .header(ContentType::JSON)
        .body(r#"{"name":"a","age":0}"#)
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

#[test]
fn test_length_counts_unicode_chars() {
    let client = Client::tracked(app()).expect("launchable");

    for name in ["🙂", ""] {
        let response = client
            .post("/unicode")
            .header(ContentType::JSON)
            .body(json!({ "name": name }).to_string())
            .dispatch();
        assert_eq!(response.status(), Status::UnprocessableEntity);
    }

    let response = client
        .post("/unicode")
        .header(ContentType::JSON)
        .body(json!({ "name": "🙂🙂" }).to_string())
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

#[test]
fn test_document_contains_constraints() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/openapi.json").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let doc = response.into_json::<Value>().expect("json document");

    let body_schema = &doc["components"]["schemas"]["BookModel"]["properties"];
    assert_eq!(body_schema["name"]["minLength"], 2);
    assert_eq!(body_schema["name"]["maxLength"], 10);
    assert_eq!(body_schema["name"]["pattern"], "^[a-z]+$");
    assert_eq!(body_schema["age"]["minimum"], 1);
    assert_eq!(body_schema["age"]["maximum"], 100);

    let form_schema = &doc["components"]["schemas"]["BookForm"]["properties"];
    assert_eq!(form_schema["name"]["minLength"], 2);
    assert_eq!(form_schema["name"]["maxLength"], 10);
    assert_eq!(form_schema["age"]["minimum"], 1);
    assert_eq!(form_schema["age"]["maximum"], 100);

    let unicode_schema = &doc["components"]["schemas"]["UnicodeModel"]["properties"];
    assert_eq!(unicode_schema["name"]["minLength"], 2);
}

#[test]
fn test_model_schema_constraints() {
    let json_schema = model_schema::<BookModel>();
    assert_eq!(json_schema["properties"]["name"]["minLength"], 2);
    assert_eq!(json_schema["properties"]["age"]["minimum"], 1);

    let form_schema = model_schema::<BookForm>();
    assert_eq!(form_schema["properties"]["name"]["minLength"], 2);
    assert_eq!(form_schema["properties"]["age"]["minimum"], 1);
}
