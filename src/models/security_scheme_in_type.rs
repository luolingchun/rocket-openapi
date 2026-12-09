use serde::{Deserialize, Serialize};

/// The place Parameters can be put when calling an Endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecuritySchemeInType {
    Query,
    Header,
    Cookie,
}
