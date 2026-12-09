//! OpenAPI Explorer UI component for rocket-openapi.

use rocket::response::content::RawHtml;

/// Explorer logo, inlined into the OpenAPI index page.
pub const LOGO: &str = include_str!("../assets/explorer.svg");

/// Look up an embedded offline asset by file name (openapi-explorer 2.4.838).
pub fn asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "bootstrap.min.css" => Some(include_bytes!("../assets/bootstrap.min.css")),
        "all.min.css" => Some(include_bytes!("../assets/all.min.css")),
        "default.min.css" => Some(include_bytes!("../assets/default.min.css")),
        "openapi-explorer.min.js" => Some(include_bytes!("../assets/openapi-explorer.min.js")),
        _ => None,
    }
}

const HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, minimum-scale=1, initial-scale=1, user-scalable=yes" />
  <title>OpenAPI Explorer</title>
  <link rel="stylesheet" href="/openapi/assets/explorer/bootstrap.min.css" />
  <link rel="stylesheet" href="/openapi/assets/explorer/all.min.css" />
  <link rel="stylesheet" href="/openapi/assets/explorer/default.min.css" />
  <script type="module" defer src="/openapi/assets/explorer/openapi-explorer.min.js"></script>
  <style>
    html, body { height: 100%; }
    :root {
      --primary: #1D2F3B;
      --secondary: #FBAF0B;
      --light: #FFFFFF;
      --gray: #465865;
      --border: #98A1A9;
    }
    openapi-explorer { height: calc(100% - 56px); }
  </style>
</head>
<body>
  <nav class="navbar navbar-dark bg-dark">
    <div class="container-fluid w-100 d-flex justify-content-between align-items-center">
      <div class="navbar-brand d-none d-sm-inline-flex align-items-center">OpenAPI Explorer</div>
      <form id="loadSpecForm" class="d-flex">
        <input id="specUrl" class="form-control me-2" type="search"
          placeholder="Your OpenAPI url here" aria-label="SpecUrl" style="max-width: 400px" />
        <button id="loadButton" class="btn btn-primary btn-sm" type="submit">Load</button>
      </form>
    </div>
  </nav>
  <openapi-explorer
    spec-url=""
    collapse
    table
    schema-description-expanded="true"
    nav-item-spacing="compact"
    show-components="true"
    bg-color="#FFFFFF"
    header-bg-color="#DEE2E6"
    nav-bg-color="#1D2F3B"
    text-color="#465865"
    nav-hover-text-color="#FFFFFF"
    primary-color="#1D2F3B"
    secondary-color="#FBAF0B">
  </openapi-explorer>
  <script>
    document.addEventListener("DOMContentLoaded", function () {
      var specUrl = document.getElementById("specUrl");
      var params = new URLSearchParams(window.location.search);
      specUrl.value = params.has("url") ? params.get("url") : __SPEC_URL__;
      document.getElementsByTagName("openapi-explorer")[0].setAttribute("spec-url", specUrl.value);
      document.getElementById("loadButton").addEventListener("click", function (event) {
        event.preventDefault();
        var newUrl = new URL(window.location);
        newUrl.searchParams.set("url", specUrl.value);
        window.location.assign(newUrl.toString());
      });
    });
  </script>
</body>
</html>"##;

/// Build an Explorer page that loads the document from `spec_url`.
pub fn explorer_ui(spec_url: &str) -> RawHtml<String> {
    let spec_url = serde_json::to_string(spec_url)
        .unwrap_or_else(|_| "\"/openapi/openapi.json\"".to_string())
        .replace('<', "\\u003c");
    RawHtml(HTML.replace("__SPEC_URL__", &spec_url))
}
