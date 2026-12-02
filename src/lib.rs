//! Minimal OpenAPI 3.0 documentation support for Rocket.
//!
//! This crate provides two building blocks:
//!
//! - [`OpenApi`]: a small builder that holds an OpenAPI 3.0 document.
//! - [`swagger_ui`]: an HTML page that renders the document with Swagger UI.
//!
//! See `examples/simple_demo.rs` for a complete Rocket application.

use rocket::response::content::RawHtml;
use serde_json::{json, Map, Value};

/// A minimal OpenAPI 3.0 document.
#[derive(Debug, Clone)]
pub struct OpenApi {
    document: Value,
}

impl OpenApi {
    /// Creates a document with the given API title and version.
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        let title = title.into();
        let version = version.into();

        Self {
            document: json!({
                "openapi": "3.0.3",
                "info": { "title": title, "version": version },
                "paths": {}
            }),
        }
    }

    /// Adds an operation to the document.
    ///
    /// `method` is a lowercase HTTP method such as `"get"` or `"post"`.
    /// `path` uses OpenAPI templates, e.g. `"/hello/{name}"`.
    /// `operation` must be a JSON object following the OpenAPI operation spec.
    pub fn add_operation(&mut self, method: &str, path: &str, operation: Value) -> &mut Self {
        let paths = self.document["paths"]
            .as_object_mut()
            .expect("paths is always a JSON object");

        let path_item = paths
            .entry(path.to_string())
            .or_insert_with(|| Value::Object(Map::new()));

        path_item
            .as_object_mut()
            .expect("path item is always a JSON object")
            .insert(method.to_ascii_lowercase(), operation);

        self
    }

    /// Returns the document as a JSON value.
    pub fn as_value(&self) -> &Value {
        &self.document
    }

    /// Serializes the document into a compact JSON string.
    pub fn to_json(&self) -> String {
        self.document.to_string()
    }
}

/// Builds a Swagger UI page that loads the OpenAPI JSON from `spec_url`.
///
/// The page uses the Swagger UI distribution from jsDelivr, so no extra
/// static assets need to be served by the Rocket application.
pub fn swagger_ui(spec_url: &str) -> RawHtml<String> {
    // JSON-encode the URL so quotes/backslashes are escaped. Escaping `<`
    // additionally prevents a `</script>` sequence from ending the script tag.
    let spec_url = serde_json::to_string(spec_url)
        .unwrap_or_else(|_| "\"/openapi.json\"".to_string())
        .replace('<', "\\u003c");

    RawHtml(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Swagger UI</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    window.onload = () => {{
      SwaggerUIBundle({{
        url: {spec_url},
        dom_id: '#swagger-ui',
        deepLinking: true,
      }});
    }};
  </script>
</body>
</html>"#
    ))
}
