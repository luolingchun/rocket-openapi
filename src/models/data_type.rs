use serde::{Deserialize, Serialize};

/// https://spec.openapis.org/oas/v3.1.0#data-types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    String,
    Number,
    Integer,
    Boolean,
    Array,
    Object,
    Null,
}
