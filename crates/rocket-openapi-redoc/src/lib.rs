//! ReDoc component for rocket-openapi.

use rocket::response::content::RawHtml;

/// ReDoc logo, inlined into the OpenAPI index page.
pub const LOGO: &str = include_str!("../assets/redoc.svg");

/// Look up an embedded offline asset by file name (redoc 3.3.0).
pub fn asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "redoc.standalone.js" => Some(include_bytes!("../assets/redoc.standalone.js")),
        _ => None,
    }
}

/// Build a ReDoc page that loads the document from `spec_url`.
pub fn redoc_ui(spec_url: &str) -> RawHtml<String> {
    let spec_url = serde_json::to_string(spec_url)
        .unwrap_or_else(|_| "\"/openapi.json\"".to_string())
        .replace('<', "\\u003c");

    RawHtml(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>ReDoc</title>
  <style>
    body {{
      margin: 0;
      padding: 0;
    }}
  </style>
</head>
<body>
  <div id="redoc"></div>
  <script type="module">
    import {{ init }} from "/openapi/assets/redoc/redoc.standalone.js";
    init({spec_url}, {{}}, document.getElementById("redoc"));
  </script>
</body>
</html>"#
    ))
}
