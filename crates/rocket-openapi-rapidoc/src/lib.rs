//! RapiDoc UI component for rocket-openapi.

use rocket::response::content::RawHtml;

/// RapiDoc logo, inlined into the OpenAPI index page.
pub const LOGO: &str = include_str!("../assets/rapidoc.svg");

/// Look up an embedded offline asset by file name (rapidoc 15.0.0).
pub fn asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "rapidoc-min.js" => Some(include_bytes!("../assets/rapidoc-min.js")),
        _ => None,
    }
}

const HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,minimum-scale=1,initial-scale=1,user-scalable=yes" />
  <title>RapiDoc</title>
  <script type="module" src="/openapi/assets/rapidoc/rapidoc-min.js"></script>
</head>
<body>
  <rapi-doc spec-url=__SPEC_URL__></rapi-doc>
  <script>
    document.querySelector("rapi-doc").setAttribute(
      "spec-url",
      new URL(__SPEC_URL__, window.location.href).href
    );
  </script>
</body>
</html>"#;

/// Build a RapiDoc page that loads the document from `spec_url`.
pub fn rapidoc_ui(spec_url: &str) -> RawHtml<String> {
    let spec_url = serde_json::to_string(spec_url)
        .unwrap_or_else(|_| "\"/openapi/openapi.json\"".to_string())
        .replace('<', "\\u003c");
    RawHtml(HTML.replace("__SPEC_URL__", &spec_url))
}
