//! The smallest example: one Rocket route, one OpenAPI JSON endpoint,
//! and one Swagger UI page.
//!
//! Run with: `cargo run --example simple_demo`
//! Then open http://localhost:8000/swagger

use rocket::response::content::RawHtml;
use rocket::serde::json::Json;
use rocket::{get, launch, routes, State};
use rocket_openapi::{swagger_ui, OpenApi};
use serde_json::{json, Value};

#[get("/")]
fn index() -> &'static str {
    "Hello from Rocket! Open /swagger to see the API docs."
}

#[get("/hello/<name>")]
fn hello(name: &str) -> Json<Value> {
    Json(json!({ "message": format!("Hello, {name}!") }))
}

#[get("/openapi.json")]
fn openapi(doc: &State<OpenApi>) -> Json<Value> {
    Json(doc.as_value().clone())
}

#[get("/swagger")]
fn swagger() -> RawHtml<String> {
    swagger_ui("/openapi.json")
}

#[launch]
fn rocket() -> _ {
    let mut api = OpenApi::new("Simple Demo API", "0.1.0");

    api.add_operation(
        "get",
        "/",
        json!({
            "summary": "Index",
            "responses": { "200": { "description": "Greeting text" } }
        }),
    )
    .add_operation(
        "get",
        "/hello/{name}",
        json!({
            "summary": "Greet a user by name",
            "parameters": [{
                "name": "name",
                "in": "path",
                "required": true,
                "schema": { "type": "string" }
            }],
            "responses": {
                "200": { "description": "JSON greeting" }
            }
        }),
    );

    rocket::build()
        .manage(api)
        .mount("/", routes![index, hello, openapi, swagger])
}
