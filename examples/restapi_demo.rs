//! A REST API with the five HTTP method macros.
//! Run with `cargo run --example restapi_demo`.

use rocket::launch;
use rocket::serde::json::{json, Json, Value};
use rocket::serde::{Deserialize, Serialize};
use rocket_openapi::request::{Body, Path, Query};
use rocket_openapi::rest::{delete, get, post, put};
use rocket_openapi::{openapi, JsonSchema};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct IdModel {
    id: i64,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
struct BookModel {
    /// Book name
    #[validate(length(min = 2))]
    name: String,
    /// Author age
    age: i64,
}

#[get("/book")]
async fn get_book(query: Query<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&query.0).expect("model is serializable"))
}

#[post("/book")]
async fn create_book(body: Body<BookModel>) -> Json<Value> {
    Json(serde_json::to_value(&body.0).expect("model is serializable"))
}

#[put("/book/<id>")]
async fn update_book(path: Path<IdModel>, body: Body<BookModel>) -> Json<Value> {
    Json(json!({
        "id": path.0.id,
        "name": body.0.name,
        "age": body.0.age,
    }))
}

#[delete("/book/<id>")]
async fn delete_book(path: Path<IdModel>) -> Json<Value> {
    Json(json!({ "id": path.0.id }))
}

#[openapi]
#[launch]
fn rocket() -> _ {
    rocket::build().mount("/", rocket::routes![get_book, create_book, update_book, delete_book])
}
