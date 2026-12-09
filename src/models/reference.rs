use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#reference-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Reference {
    #[serde(rename = "$ref")]
    pub reference: String,
}
