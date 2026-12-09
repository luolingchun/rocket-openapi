use serde::{Deserialize, Serialize};

/// The place Parameters can be put when calling an Endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterInType {
    Query,
    Path,
    Header,
    Cookie,
}

impl std::fmt::Display for ParameterInType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Query => "query",
            Self::Path => "path",
            Self::Header => "header",
            Self::Cookie => "cookie",
        };
        write!(f, "{value}")
    }
}
