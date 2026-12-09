//! Shared configuration values used by the test suite.

use rocket::serde::json::{json, Value};

#[allow(dead_code)]
pub fn swagger_config() -> Value {
    json!({
        "docExpansion": "none",
        "validatorUrl": null,
        "tryItOutEnabled": true,
        "filter": true,
        "tagsSorter": "alpha",
        "persistAuthorization": true,
    })
}

pub fn jwt() -> Value {
    json!([{ "jwt": [] }])
}
