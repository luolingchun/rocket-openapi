//! Stoplight Elements UI component for rocket-openapi.

use rocket::response::content::RawHtml;

/// Elements logo, inlined into the OpenAPI index page.
pub const LOGO: &str = include_str!("../assets/elements.svg");

/// Look up an embedded offline asset by file name (@stoplight/elements 9.0.30).
pub fn asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "styles.min.css" => Some(include_bytes!("../assets/styles.min.css")),
        "web-components.min.js" => Some(include_bytes!("../assets/web-components.min.js")),
        _ => None,
    }
}

const HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no" />
  <title>Elements</title>
  <link rel="stylesheet" href="/openapi/assets/elements/styles.min.css" />
  <script src="/openapi/assets/elements/web-components.min.js"></script>
</head>
<body>
  <elements-api apiDescriptionUrl=__SPEC_URL__ router="hash"></elements-api>
  <script>
    document.querySelector("elements-api").setAttribute(
      "apiDescriptionUrl",
      new URL(__SPEC_URL__, window.location.href).href
    );
  </script>
</body>
</html>"#;

/// Build an Elements page that loads the document from `spec_url`.
pub fn elements_ui(spec_url: &str) -> RawHtml<String> {
    let spec_url = serde_json::to_string(spec_url)
        .unwrap_or_else(|_| "\"/openapi/openapi.json\"".to_string())
        .replace('<', "\\u003c");
    RawHtml(HTML.replace("__SPEC_URL__", &spec_url))
}
