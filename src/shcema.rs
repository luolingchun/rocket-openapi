//! Inline JSON Schema marker for a list of Rocket's native upload fields.
//!
//! The unified `JsonSchema` derive rewrites `Vec<TempFile<'_>>` fields to this
//! marker via `#[schemars(with = ...)]`. It reports `inline_schema()`, so the
//! generated document keeps the schema inline instead of adding a `$ref`.
//! Single `TempFile<'_>` fields reuse the existing `models::UploadFile` marker.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};

/// Schema marker for a `Vec<TempFile<'_>>` field.
#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct BinaryFiles;

impl JsonSchema for BinaryFiles {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("BinaryFiles")
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        serde_json::from_value(serde_json::json!({
            "type": "array",
            "items": { "type": "string", "format": "binary" }
        }))
        .expect("binary files schema is valid")
    }
}
