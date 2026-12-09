use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#server-variable-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerVariable {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enum_values: Option<Vec<String>>,
    pub default: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
