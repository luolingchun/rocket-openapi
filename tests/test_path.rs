//! Tests for the `Path<T>` guard.

use rocket::http::Status;
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Path;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
enum Language {
    #[serde(rename = "Chinese")]
    Cn,
    #[serde(rename = "English")]
    En,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookPath {
    name: Language,
}

#[get("/book/<name>")]
fn get_path(path: Path<BookPath>) -> Json<Value> {
    Json(serde_json::to_value(&path.0).expect("model is serializable"))
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![get_path])
}

#[test]
fn test_path() {
    let client = Client::tracked(app()).expect("launchable");
    let response = client.get("/openapi/openapi.json").dispatch();
    assert_eq!(response.status(), Status::Ok);
    let document = response.into_json::<Value>().expect("json document");
    assert!(document["components"]["schemas"]["Language"].is_object());
    let operation = &document["paths"]["/book/{name}"]["get"];
    assert_eq!(operation["parameters"][0]["name"], "name");
    assert_eq!(operation["parameters"][0]["in"], "path");

    let response = client.get("/book/English").dispatch();
    assert_eq!(response.status(), Status::Ok);
    assert_eq!(
        response.into_json::<Value>().expect("json body"),
        json!({ "name": "English" })
    );
}
