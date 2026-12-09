use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#discriminator-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Discriminator {
    #[serde(rename = "propertyName")]
    pub property_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mapping: Option<BTreeMap<String, String>>,
}
