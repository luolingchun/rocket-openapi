//! Tests for the `Form<T>` guard and multipart form documentation.
//! Form values are kept as strings so non-strict input is accepted.

use rocket::form::FromForm;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{Json, Value};
use rocket::serde::Serialize;
use rocket_openapi::openapi;
use rocket_openapi::request::Form;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;

#[derive(Debug, FromForm, Serialize, JsonSchema)]
struct BookModel {
    str_: String,
    str_list: Vec<String>,
    #[field(default = String::new())]
    int_: String,
    #[field(default = Vec::new())]
    int_list: Vec<String>,
    #[field(default = String::new())]
    float_: String,
    #[field(default = Vec::new())]
    float_list: Vec<String>,
    #[field(default = String::new())]
    bool_: String,
    #[field(default = Vec::new())]
    bool_list: Vec<String>,
}

#[post("/book")]
async fn create_book(form: Form<BookModel>) -> Json<Value> {
    let form = form.0.into_inner();
    Json(serde_json::to_value(&form).expect("form is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![create_book])
}

fn body(pairs: &[(&str, &str)]) -> String {
    serde_urlencoded::to_string(pairs).expect("pairs encode")
}

#[test]
fn test_post() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .post("/book")
        .header(ContentType::Form)
        .body(body(&[("str_", "test"), ("str_list", "file1"), ("str_list", "file2")]))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}

#[test]
fn test_post_with_non_strict() {
    let client = Client::tracked(app()).expect("launchable");
    let pairs = [
        ("str_", "123"),
        ("str_list", "file1"),
        ("str_list", "123"),
        ("int_", "123"),
        ("int_list", "1"),
        ("int_list", "2"),
        ("float_", "123.0"),
        ("float_list", "1.0"),
        ("float_list", "2.0"),
        ("bool_", "true"),
        ("bool_list", "true"),
        ("bool_list", "0"),
    ];
    let response = client
        .post("/book")
        .header(ContentType::Form)
        .body(body(&pairs))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
}
