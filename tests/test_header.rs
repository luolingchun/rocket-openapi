//! Tests for the `Header<T>` guard.

use rocket::http::{Header as HttpHeader, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Header;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
enum TypeEnum {
    A,
    B,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct AuthorModel {
    name: String,
    age: i64,
}

#[allow(non_snake_case)]
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookHeader {
    #[serde(default, rename = "Hello1", alias = "hello1")]
    Hello1: Option<String>,
    #[serde(default)]
    authors: Option<Vec<AuthorModel>>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    hello2: Option<String>,
    #[serde(default)]
    api_key: Option<String>,
    #[serde(default)]
    api_type: Option<TypeEnum>,
    #[serde(default, rename = "x-hello")]
    x_hello: Option<String>,
    #[serde(default)]
    null: Option<Value>,
}

impl BookHeader {
    fn into_value(self) -> Value {
        json!({
            "Hello1": self.Hello1,
            "api_key": self.api_key,
            "api_type": self.api_type,
            "authors": self.authors,
            "hello2": self.hello2,
            "name": self.name,
            "null": self.null,
            "x-hello": self.x_hello,
        })
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(transparent)]
struct BookHeaderTransparent(BookHeader);

#[get("/header")]
fn get_book(header: Header<BookHeader>) -> Json<Value> {
    Json(header.0.into_value())
}

#[get("/header/transparent")]
fn get_book_transparent(header: Header<BookHeaderTransparent>) -> Json<Value> {
    Json(header.0 .0.into_value())
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![get_book, get_book_transparent])
}

fn expected() -> Value {
    json!({
        "Hello1": "111",
        "api_key": "333",
        "api_type": "A",
        "authors": null,
        "hello2": "222",
        "name": null,
        "null": null,
        "x-hello": "444",
    })
}

#[test]
fn test_header() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .get("/header")
        .header(HttpHeader::new("Hello1", "111"))
        .header(HttpHeader::new("hello2", "222"))
        .header(HttpHeader::new("api_key", "333"))
        .header(HttpHeader::new("api_type", "A"))
        .header(HttpHeader::new("x-hello", "444"))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.into_json::<Value>().expect("json body"), expected());
}

#[test]
fn test_header_transparent() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .get("/header/transparent")
        .header(HttpHeader::new("Hello1", "111"))
        .header(HttpHeader::new("hello2", "222"))
        .header(HttpHeader::new("api_key", "333"))
        .header(HttpHeader::new("api_type", "A"))
        .header(HttpHeader::new("x-hello", "444"))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(response.into_json::<Value>().expect("json body"), expected());
}
