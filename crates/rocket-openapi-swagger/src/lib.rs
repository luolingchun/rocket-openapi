//! Swagger UI component for rocket-openapi.

use rocket::response::content::RawHtml;

/// Swagger UI logo, inlined into the OpenAPI index page.
pub const LOGO: &str = include_str!("../assets/swagger.svg");

/// Look up an embedded offline asset by file name (swagger-ui-dist 5.36.0).
pub fn asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "swagger-ui-bundle.js" => Some(include_bytes!("../assets/swagger-ui-bundle.js")),
        "swagger-ui.css" => Some(include_bytes!("../assets/swagger-ui.css")),
        _ => None,
    }
}

/// Build a Swagger UI page that loads the document from `spec_url`.
pub fn swagger_ui(spec_url: &str) -> RawHtml<String> {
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
  <link rel="stylesheet" href="/openapi/assets/swagger/swagger-ui.css" />
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="/openapi/assets/swagger/swagger-ui-bundle.js"></script>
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
