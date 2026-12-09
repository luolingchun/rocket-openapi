use std::borrow::Cow;

use schemars::JsonSchema;
use schemars::Schema;
use schemars::SchemaGenerator;

/// Schema marker for an uploaded file.
///
/// This is not a runtime guard. Models deriving [`crate::schema::JsonSchema`]
/// document `rocket::fs::TempFile` fields with this binary schema
/// automatically, while handlers keep Rocket's native upload behaviour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UploadFile;

impl JsonSchema for UploadFile {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("UploadFile")
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        serde_json::from_value(serde_json::json!({
            "type": "string",
            "format": "binary"
        }))
        .expect("binary file schema is valid")
    }
}
