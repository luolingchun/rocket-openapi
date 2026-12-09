//! A minimal API with OpenAPI documentation UIs.
//! Run with `cargo run --example simple_demo`, then open http://localhost:8000/openapi.

use rocket::launch;
use rocket::serde::json::Json;
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::openapi;
use rocket_openapi::request::Query;
use rocket_openapi::rest::get;
use rocket_openapi::JsonSchema;

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    name: String,
    age: i64,
}

#[get("/book")]
async fn get_book(query: Query<BookModel>) -> Json<BookModel> {
    println!("{}", serde_json::to_string(&query.0).expect("model is serializable"));
    Json(query.0)
}

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book])
}
