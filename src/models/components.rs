use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// https://spec.openapis.org/oas/v3.1.0#components-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Components {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schemas: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub responses: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<BTreeMap<String, Value>>,
    #[serde(rename = "requestBodies", skip_serializing_if = "Option::is_none")]
    pub request_bodies: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, Value>>,
    #[serde(rename = "securitySchemes", skip_serializing_if = "Option::is_none")]
    pub security_schemes: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callbacks: Option<BTreeMap<String, Value>>,
    #[serde(rename = "pathItems", skip_serializing_if = "Option::is_none")]
    pub path_items: Option<BTreeMap<String, Value>>,
}

impl Components {
    /// Insert schemas collected from query models, creating the map on demand.
    pub fn extend_schemas(&mut self, schemas: impl IntoIterator<Item = (String, Value)>) {
        self.schemas.get_or_insert_with(BTreeMap::new).extend(schemas);
    }
}
