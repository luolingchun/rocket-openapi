use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#external-documentation-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExternalDocumentation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub url: String,
}
