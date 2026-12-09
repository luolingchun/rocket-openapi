//! Custom response definitions on routes.
//! The `/api` prefix is part of each route path.
//! Run with `cargo run --example response_demo`.

use rocket::launch;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Body;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;
use rocket_openapi::{Info, OpenAPI, ResponseDefinitions};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    age: i64,
}

fn custom_json() -> Value {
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
    responses = ResponseDefinitions::new().raw("200", custom_json())
)]
async fn response3(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

fn api() -> OpenAPI {
    let info = Info {
        title: "Rocket API".into(),
        version: "1.0.0".into(),
        ..Default::default()
    };
    OpenAPI::new()
        .info(info)
        .responses(ResponseDefinitions::new().description("200", "OK"))
        .register_schema::<BookModel>()
}

#[openapi(api())]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![response1, response2, response3])
}
