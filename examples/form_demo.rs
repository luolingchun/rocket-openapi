//! Multipart form handling with an uploaded file.
//! Run with `cargo run --example form_demo`.

use rocket::form::FromForm;
use rocket::launch;
use rocket::serde::json::{Json, Value};
use rocket::serde::Serialize;
use rocket_openapi::openapi;
use rocket_openapi::request::Form;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;

#[derive(Debug, FromForm, Serialize, JsonSchema)]
struct BookModel {
    name: String,
    files: Vec<String>,
}

#[post("/book")]
async fn create_book(form: Form<BookModel>) -> Json<Value> {
    let form = form.0.into_inner();
    Json(serde_json::to_value(&form).expect("form is serializable"))
}

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![create_book])
}
