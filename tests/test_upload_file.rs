//! Multipart form handling tests.
//!
//! Covers the `Form<T>` guard with Rocket's `TempFile` fields and the generated
//! `multipart/form-data` request body schema.

use rocket::form::FromForm;
use rocket::fs::TempFile;
use rocket::http::{ContentType, Status};
use rocket::local::blocking::Client;
use rocket::serde::json::{json, Value};
use rocket_openapi::request::Form;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;
use rocket_openapi::{openapi, OpenAPI};

fn raw_name<'a>(file: &'a TempFile<'_>) -> Option<&'a str> {
    file.raw_name()
        .map(|name| name.dangerous_unsafe_unsanitized_raw().as_str())
}

#[derive(Debug, FromForm, JsonSchema)]
struct UploadFileForm<'r> {
    file: TempFile<'r>,
    file_type: String,
}

#[derive(Debug, FromForm, JsonSchema)]
struct UploadFilesForm<'r> {
    files: Vec<TempFile<'r>>,
    file_type: String,
}

#[post(
    "/upload/file",
    summary = "Upload a file",
    tags = ["upload"]
)]
async fn upload_file(form: Form<UploadFileForm<'_>>) -> Value {
    let form = form.0.into_inner();
    json!({
        "name": raw_name(&form.file),
        "content_type": form.file.content_type().map(|c| c.to_string()),
        "file_type": form.file_type,
    })
}

#[post(
    "/upload/files",
    summary = "Upload files",
    tags = ["upload"]
)]
async fn upload_files(form: Form<UploadFilesForm<'_>>) -> Value {
    let form = form.0.into_inner();
    json!({
        "count": form.files.len(),
        "names": form
            .files
            .iter()
            .map(|file| raw_name(file).unwrap_or("").to_string())
            .collect::<Vec<_>>(),
        "file_type": form.file_type,
    })
}

#[openapi]
fn app() -> rocket::Rocket<rocket::Build> {
    rocket::build().mount("/", rocket::routes![upload_file, upload_files])
}

const BOUNDARY: &str = "X-BOUNDARY";

fn multipart() -> ContentType {
    ContentType::new("multipart", "form-data").with_params([("boundary", BOUNDARY)])
}

#[test]
fn test_upload_file() {
    let client = Client::tracked(app()).expect("launchable");
    let body = [
        "--X-BOUNDARY\r\n",
        "Content-Disposition: form-data; name=\"file_type\"\r\n\r\n",
        "t\r\n",
        "--X-BOUNDARY\r\n",
        "Content-Disposition: form-data; name=\"file\"; filename=\"test.txt\"\r\n",
        "Content-Type: text/plain\r\n\r\n",
        "xxx\r\n",
        "--X-BOUNDARY--\r\n",
    ]
    .concat();

    let response = client.post("/upload/file").header(multipart()).body(body).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["name"], "test.txt");
    assert_eq!(value["content_type"], "text/plain");
    assert_eq!(value["file_type"], "t");
}

#[test]
fn test_upload_files() {
    let client = Client::tracked(app()).expect("launchable");
    let body = [
        "--X-BOUNDARY\r\n",
        "Content-Disposition: form-data; name=\"file_type\"\r\n\r\n",
        "t\r\n",
        "--X-BOUNDARY\r\n",
        "Content-Disposition: form-data; name=\"files\"; filename=\"file1.txt\"\r\n",
        "Content-Type: text/plain\r\n\r\n",
        "file1\r\n",
        "--X-BOUNDARY\r\n",
        "Content-Disposition: form-data; name=\"files\"; filename=\"file2.txt\"\r\n",
        "Content-Type: text/plain\r\n\r\n",
        "file2\r\n",
        "--X-BOUNDARY--\r\n",
    ]
    .concat();

    let response = client.post("/upload/files").header(multipart()).body(body).dispatch();
    assert_eq!(response.status(), Status::Ok);
    let value: Value = response.into_json().expect("json body");
    assert_eq!(value["count"], 2);
    assert_eq!(value["names"][0], "file1.txt");
    assert_eq!(value["names"][1], "file2.txt");
    assert_eq!(value["file_type"], "t");
}

#[test]
fn test_form_openapi_document() {
    let api = OpenAPI::new();
    let doc = api.as_value();

    let single = &doc["paths"]["/upload/file"]["post"];
    assert_eq!(single["summary"], "Upload a file");
    let body = &single["requestBody"];
    assert!(body.is_object());
    assert_eq!(
        body["content"]["multipart/form-data"]["schema"]["$ref"],
        "#/components/schemas/UploadFileForm"
    );

    let multiple = &doc["paths"]["/upload/files"]["post"];
    assert_eq!(
        multiple["requestBody"]["content"]["multipart/form-data"]["schema"]["$ref"],
        "#/components/schemas/UploadFilesForm"
    );
    assert_eq!(
        multiple["requestBody"]["content"]["multipart/form-data"]["encoding"]["files"]["style"],
        "form"
    );
    assert_eq!(
        multiple["requestBody"]["content"]["multipart/form-data"]["encoding"]["files"]["explode"],
        true
    );

    let schema = &doc["components"]["schemas"]["UploadFileForm"];
    assert_eq!(schema["properties"]["file"]["type"], "string");
    assert_eq!(schema["properties"]["file"]["format"], "binary");
}
