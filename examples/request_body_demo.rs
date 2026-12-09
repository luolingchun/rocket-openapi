//! JSON request body bound to a model.
//! Run with `cargo run --example request_body_demo`.

use rocket::launch;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Body;
use rocket_openapi::rest::post;
use rocket_openapi::schema::model_schema;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    age: i64,
}

#[post(
    "/json",
    request_body = json!({
        "description": "The json request body",
        "content": {
            "application/custom+json": { "schema": model_schema::<BookModel>() }
        }
    })
)]
async fn post_json(body: Body<BookModel>) -> Json<Value> {
    println!("{}", serde_json::to_string(&body.0).expect("model is serializable"));
    Json(json!({ "message": "Hello World" }))
}

#[post(
    "/text",
    request_body = json!({
        "description": "The multi request body",
        "content": {
            "text/plain": { "schema": { "type": "string" } },
            "text/html": { "schema": { "type": "string" } },
            "image/png": { "schema": { "type": "string", "format": "binary" } }
        }
    })
)]
async fn post_text() -> Json<Value> {
    Json(json!({ "message": "Hello World" }))
}

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![post_json, post_text])
}
