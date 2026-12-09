//! Tests for the `Cookie<T>` guard.

use rocket::http::{Cookie as RocketCookie, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::request::Cookie;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;
use rocket_openapi::{openapi, OpenAPI};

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

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookCookie {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    authors: Option<Vec<AuthorModel>>,
    #[serde(default)]
    token: Option<String>,
    #[serde(default)]
    token_type: Option<TypeEnum>,
}

#[post("/cookie")]
fn post_cookie(cookie: Cookie<BookCookie>) -> Json<Value> {
    Json(serde_json::to_value(&cookie.0).expect("model is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![post_cookie])
}

#[test]
fn test_cookie() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client
        .post("/cookie")
        .cookie(RocketCookie::new("token", "xxx"))
        .cookie(RocketCookie::new("token_type", "A"))
        .dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().expect("json body"),
        json!({
            "authors": null,
            "name": null,
            "token": "xxx",
            "token_type": "A",
        })
    );
}

#[test]
fn test_cookie_openapi_document() {
    let api = OpenAPI::new();
    let doc = api.as_value();
    let operation = &doc["paths"]["/cookie"]["post"];
    let parameters = operation["parameters"].as_array().expect("parameters");
    let find = |name: &str| parameters.iter().find(|item| item["name"] == name).expect("parameter");

    assert_eq!(find("name")["in"], "cookie");
    assert_eq!(find("name")["required"], false);
    assert_eq!(find("token")["in"], "cookie");
    assert_eq!(
        find("token_type")["schema"]["anyOf"][0]["$ref"],
        "#/components/schemas/TypeEnum"
    );
    assert!(doc["components"]["schemas"]["TypeEnum"].is_object());
}
