use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::MediaType;

/// https://spec.openapis.org/oas/v3.1.0#request-body-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RequestBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub content: BTreeMap<String, MediaType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}
