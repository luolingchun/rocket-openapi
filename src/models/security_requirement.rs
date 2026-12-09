use std::collections::BTreeMap;

/// https://spec.openapis.org/oas/v3.1.0#security-requirement-object
pub type SecurityRequirement = BTreeMap<String, Vec<String>>;
