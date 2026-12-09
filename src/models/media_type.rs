use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Encoding;

/// https://spec.openapis.org/oas/v3.1.0#media-type-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MediaType {
    /// Serialized as `schema` in the document.
    #[serde(rename = "schema", skip_serializing_if = "Option::is_none")]
    pub media_type_schema: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub example: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encoding: Option<BTreeMap<String, Encoding>>,
}
