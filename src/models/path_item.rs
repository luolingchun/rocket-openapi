use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Operation, Server};

/// https://spec.openapis.org/oas/v3.1.0#path-item-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PathItem {
    #[serde(rename = "$ref", skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub get: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub put: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delete: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<Value>>,
}

impl PathItem {
    /// Assign an operation to a lowercase HTTP method.
    pub fn set(&mut self, method: &str, operation: Operation) {
        match method.to_ascii_lowercase().as_str() {
            "get" => self.get = Some(operation),
            "put" => self.put = Some(operation),
            "post" => self.post = Some(operation),
            "delete" => self.delete = Some(operation),
            "options" => self.options = Some(operation),
            "head" => self.head = Some(operation),
            "patch" => self.patch = Some(operation),
            "trace" => self.trace = Some(operation),
            _ => {}
        }
    }
}
