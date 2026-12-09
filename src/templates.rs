//! HTML templates for the OpenAPI documentation entry page.
//!
//! The page is a grid of cards, one for each documentation UI enabled by
//! Cargo features at compile time.

#[cfg(feature = "swagger")]
const SWAGGER_LOGO: &str = rocket_openapi_swagger::LOGO;
#[cfg(feature = "redoc")]
const REDOC_LOGO: &str = rocket_openapi_redoc::LOGO;
#[cfg(feature = "rapidoc")]
const RAPIDOC_LOGO: &str = rocket_openapi_rapidoc::LOGO;
#[cfg(feature = "rapipdf")]
const RAPIPDF_LOGO: &str = rocket_openapi_rapipdf::LOGO;
#[cfg(feature = "scalar")]
const SCALAR_LOGO: &str = rocket_openapi_scalar::LOGO;
#[cfg(feature = "elements")]
const ELEMENTS_LOGO: &str = rocket_openapi_elements::LOGO;
#[cfg(feature = "explorer")]
const EXPLORER_LOGO: &str = rocket_openapi_explorer::LOGO;

const FAVICON: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABgAAAAYCAYAAADgdz34AAAC1klEQVR4AaxUXUgUURT+7oxl\
    iT/06Ev0GGkYCUFYORtJ6e6KO2EPQVD0YEFRGPTa9hgFFT0EEeSLD0W6a7qjQbKzZRaRUmSCKBFRD0FpCEHW7j2dmWYm150\
    p/y73m3POPfd83+XOmVGwikOL9e/SdOOKFjPSWiw1y6BVEQjpqcNM1gfIJyA6B5DG5y4jYHpFAvtaH2y0iInQyYRhRt4UAp\
    PLFtD4OrJZ9TkzFhDzmj1JIrMsAa2l7zis6wAqbaaAB5O/YARkA5brW/pSEOK2k/4GEjFViiqQvOisueZpOhnuWpKApqfuC\
    yGaXAYzEd5gJpuSgz1N47xmMv5OKW9YwaIEQrpRp7X0xkE4aBXZIByzrfsQSqnrApQwe6J3rfifAlrMuMYYI6IhCOWCVeBB\
    EdWuv1sfqAToshNPgNR2x0eggKYbV7noDKPK3ZxnCbXcojctqJR7B4jN4CEUpd1MNr5n156+AvW6cRpEZ+0dgQ+yPqYTnLa\
    wji3fIM6nuxoNy3fhKyCItvAGq8d/sF3c5C7KJMLuNXk1vgLcHScZOxnrAZHfHfAZTG4mo3GfDHwF5m8kyOH5sZ8vhbA7xi\
    /3XwG+rl8FhQIdcIYAZr9/+DTlhAUmUKCuuacsFDPq/7SneAtBDSzWBojr/DaPwhkSNDUy0lZ4CCdfKBCPK3v1ge1qtmgTg\
    aqh0BFV4pDZHXmUTkZuCeTuOLWOoVOO42vyBFpb76l7RnfUZIUktRgNlMuO56ho0PkV2ATpRPQ1hHjIwUeAtmYS0WfsB848\
    gS/Z8mopaK0iab9A7pWiKtNqefHMwmqCvARQo5mIjC3MLYw9gdpobwn4f1IkcEBR5ShBfKWK0gmzI1TwLWS6I+nFkFtinkD\
    JmjUVJOcaVIlhyuFzELlVtBR4Aor8uU2q6JzL0ct0zcgbv5Mvhdjd6wlkks39j7uik0OpyAziceluWKn1BFZKFFT/GwAA//\
    9oRUy4AAAABklEQVQDAECwC0B9AFUYAAAAAElFTkSuQmCC";

const OPENAPI_HTML_TEMPLATE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <title>APIdoc</title>
    <link rel="shortcut icon" href="__FAVICON__">
    <style>
        body {
            background-color: #131417;
            display: flex;
            justify-content: center;
            align-items: center;
            height: 100vh;
            margin: 0;
        }
        .grid {
            display: grid;
            grid-template-columns: repeat(6, 1fr);
            grid-gap: 36px;
        }
        .box {
            grid-column: span 2;
            width: 300px;
            height: 200px;
            background: #2c303a;
            border-radius: 30px;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            position: relative;
            transform: scale(1);
            transition: all .3s ease;
        }
        /* Dealing with 2 orphan items */
        .box:last-child:nth-child(3n - 1) {
            grid-column-end: -2;
        }
        .box:nth-last-child(2):nth-child(3n + 1) {
            grid-column-end: 4;
        }
        /* Dealing with single orphan */
        .box:last-child:nth-child(3n - 2) {
            grid-column-end: 5;
        }
        .box:hover {
            transform: scale(1.1);
            box-shadow: 0 0 20px #333743f0;
        }
        .box a {
            color: white;
            font-size: 30px;
            user-select: none;
        }
        .box svg {
            user-select: none;
            height: 64px;
            width: auto;
            max-width: 64px;
            margin-bottom: 10px;
        }
        .empty {
            color: white;
            grid-column: span 2;
            display: flex;
            flex-direction: column;
            grid-column-end: 5;
        }
        .empty code {
            font-family: Consolas;
            background-color: #404348;
            border-radius: 5px;
            padding: 5px;
            font-size: 12px;
        }
    </style>
</head>
<body>
<div class="grid">
__OPENAPI_UI_CARDS__
</div>
</body>
</html>"#;

const EMPTY_STATE: &str = r#"<div class="empty">
    <p>Please enable at least one optional UI:</p>
    <p><code>rocket-openapi = { features = [
        "swagger", "redoc", "rapidoc", "rapipdf", "scalar", "elements", "explorer"
    ] }</code></p>
</div>"#;

#[cfg(feature = "swagger")]
fn swagger_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/swagger';return false">
    {SWAGGER_LOGO}
    <a>Swagger UI</a>
</div>"#
    )
}

#[cfg(feature = "redoc")]
fn redoc_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/redoc';return false">
    {REDOC_LOGO}
    <a>ReDoc</a>
</div>"#
    )
}

#[cfg(feature = "rapidoc")]
fn rapidoc_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/rapidoc';return false">
    {RAPIDOC_LOGO}
    <a>RapiDoc</a>
</div>"#
    )
}

#[cfg(feature = "rapipdf")]
fn rapipdf_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/rapipdf';return false">
    {RAPIPDF_LOGO}
    <a>RapiPDF</a>
</div>"#
    )
}

#[cfg(feature = "scalar")]
fn scalar_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/scalar';return false">
    {SCALAR_LOGO}
    <a>Scalar</a>
</div>"#
    )
}

#[cfg(feature = "elements")]
fn elements_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/elements';return false">
    {ELEMENTS_LOGO}
    <a>Elements</a>
</div>"#
    )
}

#[cfg(feature = "explorer")]
fn explorer_card() -> String {
    format!(
        r#"<div class="box" onclick="window.location.href='/openapi/explorer';return false">
    {EXPLORER_LOGO}
    <a>Explorer</a>
</div>"#
    )
}

/// Build the `/openapi` landing page from the UIs enabled by Cargo features.
pub fn openapi_index_html() -> String {
    #[allow(unused_mut)]
    let mut cards = String::new();
    #[cfg(feature = "swagger")]
    cards.push_str(&swagger_card());
    #[cfg(feature = "redoc")]
    cards.push_str(&redoc_card());
    #[cfg(feature = "rapidoc")]
    cards.push_str(&rapidoc_card());
    #[cfg(feature = "rapipdf")]
    cards.push_str(&rapipdf_card());
    #[cfg(feature = "scalar")]
    cards.push_str(&scalar_card());
    #[cfg(feature = "elements")]
    cards.push_str(&elements_card());
    #[cfg(feature = "explorer")]
    cards.push_str(&explorer_card());

    if cards.is_empty() {
        cards.push_str(EMPTY_STATE);
    }

    OPENAPI_HTML_TEMPLATE
        .replace("__OPENAPI_UI_CARDS__", &cards)
        .replace("__FAVICON__", FAVICON)
}
