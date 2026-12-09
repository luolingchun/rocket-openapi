//! Repeated query parameters bound to a list.
//! The `/api` prefix is part of the route path.
//! Run with `cargo run --example query_list_demo`.

use rocket::launch;
use rocket::serde::json::{Json, Value};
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

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
