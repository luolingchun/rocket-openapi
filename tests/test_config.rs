//! Tests for configuration values written into the OpenAPI document.

mod config;

use rocket::serde::json::{json, Value};
use rocket_openapi::{ExternalDocumentation, OpenAPI, Server};

struct Config {
    swagger_config: Value,
    jwt: Value,
}

impl Config {
    fn load() -> Self {
        Self {
            swagger_config: config::swagger_config(),
            jwt: config::jwt(),
        }
    }

    fn apply(self, api: OpenAPI) -> OpenAPI {
        let swagger = self.swagger_config;
        api.servers([Server {
            url: swagger["docExpansion"].as_str().unwrap_or("").to_string(),
            ..Default::default()
        }])
        .external_docs(ExternalDocumentation {
            url: swagger["tagsSorter"].as_str().unwrap_or("").to_string(),
            ..Default::default()
        })
        .with_spec(|spec| {
            spec.security = Some(serde_json::from_value(self.jwt).expect("security config"));
        })
    }
}

#[test]
fn test_config() {
    let config = Config::load();
    let api = config.apply(OpenAPI::new());
    let doc = api.as_value();

    assert_eq!(doc["servers"][0]["url"], "none");
    assert_eq!(doc["externalDocs"]["url"], "alpha");
    assert_eq!(doc["security"], json!([{ "jwt": [] }]));
}
