use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#xml-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct XML {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    pub attribute: bool,
    pub wrapped: bool,
}
