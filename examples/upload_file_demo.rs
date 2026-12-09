//! File upload through a multipart form.
//! Run with `cargo run --example upload_file_demo`.

use rocket::data::{Limits, ToByteUnit};
use rocket::form::FromForm;
use rocket::fs::TempFile;
use rocket::launch;
use rocket::serde::json::{json, Json, Value};
use rocket_openapi::openapi;
use rocket_openapi::request::Form;
use rocket_openapi::rest::post;
use rocket_openapi::JsonSchema;

#[derive(Debug, FromForm, JsonSchema)]
struct UploadFileForm<'r> {
    file: TempFile<'r>,
    file_type: Option<String>,
}

#[derive(Debug, FromForm, JsonSchema)]
struct UploadFilesForm<'r> {
    files: Vec<TempFile<'r>>,
    file_type: Option<String>,
}

#[post("/upload/file")]
async fn upload_file(form: Form<UploadFileForm<'_>>) -> Json<Value> {
    let mut form = form.0.into_inner();
    let raw_name = form
        .file
        .raw_name()
        .map(|name| name.dangerous_unsafe_unsanitized_raw().as_str())
        .unwrap_or("upload.bin");
    println!("{}", raw_name);
    println!("{:?}", form.file_type);
    let safe_name = form.file.name().unwrap_or("upload.bin").to_string();
    let target = std::env::current_dir().expect("current directory").join(safe_name);
    form.file
        .persist_to(&target)
        .await
        .expect("uploaded file can be written");
    println!("saved to {}", target.display());
    Json(json!({ "code": 0, "message": "ok" }))
}

#[post("/upload/files")]
async fn upload_files(form: Form<UploadFilesForm<'_>>) -> Json<Value> {
    let form = form.0.into_inner();
    println!("{}", form.files.len());
    println!("{:?}", form.file_type);
    Json(json!({ "code": 0, "message": "ok" }))
}

#[openapi]
#[launch]
fn rocket() -> _ {
    // Rocket defaults `file` to 1MiB and `data-form` to 2MiB; raise both for the demo.
    let limits = Limits::default()
        .limit("file", 10.mebibytes())
        .limit("data-form", 10.mebibytes());
    // Keep temp files on the same filesystem as the save target so `persist_to` can rename them.
    let dir = std::env::current_dir().expect("current directory");
    let figment = rocket::Config::figment()
        .merge(("temp_dir", dir))
        .merge(("limits", limits));

    rocket::custom(figment).mount("/", rocket::routes![upload_file, upload_files])
}
