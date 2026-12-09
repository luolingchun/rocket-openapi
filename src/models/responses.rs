use std::collections::BTreeMap;

use serde_json::Value;

/// https://spec.openapis.org/oas/v3.1.0#responses-object
pub type Responses = BTreeMap<String, Value>;
