use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// JSON shape produced by Rocket's default catcher for errors such as 422.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValidationErrorModel {
    /// Structured error details.
    pub error: ValidationErrorDetail,
}

/// Detail object carried by Rocket's default catcher.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[schemars(inline)]
pub struct ValidationErrorDetail {
    /// HTTP status code.
    pub code: u16,
    /// Reason phrase for the status code.
    pub reason: String,
    /// Human-readable explanation of the error.
    pub description: String,
}
