use std::collections::BTreeMap;

use super::PathItem;

/// https://spec.openapis.org/oas/v3.1.0#paths-object
pub type Paths = BTreeMap<String, PathItem>;
