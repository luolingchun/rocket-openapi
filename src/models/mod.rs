//! OpenAPI 3.1 schema types, created according to the specification:
//! https://github.com/OAI/OpenAPI-Specification/blob/main/versions/3.1.0.md
//!
//! One file per model. Fields optional in the specification are skipped when
//! serializing so the generated JSON omits unset values.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod callback;
mod components;
mod contact;
mod data_type;
mod discriminator;
mod encoding;
mod example;
mod external_documentation;
mod file;
mod header;
mod info;
mod license;
mod link;
mod media_type;
mod oauth_flow;
mod oauth_flows;
mod operation;
mod parameter;
mod parameter_in_type;
mod path_item;
mod paths;
mod reference;
mod request_body;
mod response;
mod responses;
mod schema;
mod security_requirement;
mod security_scheme;
mod security_scheme_in_type;
mod server;
mod server_variable;
mod style_values;
mod tag;
mod validation_error;
mod xml;

pub use callback::Callback;
pub use components::Components;
pub use contact::Contact;
pub use data_type::DataType;
pub use discriminator::Discriminator;
pub use encoding::Encoding;
pub use example::Example;
pub use external_documentation::ExternalDocumentation;
pub use file::UploadFile;
pub use header::Header;
pub use info::Info;
pub use license::License;
pub use link::Link;
pub use media_type::MediaType;
pub use oauth_flow::OAuthFlow;
pub use oauth_flows::OAuthFlows;
pub use operation::Operation;
pub use parameter::Parameter;
pub use parameter_in_type::ParameterInType;
pub use path_item::PathItem;
pub use paths::Paths;
pub use reference::Reference;
pub use request_body::RequestBody;
pub use response::Response;
pub use responses::Responses;
pub use schema::Schema;
pub use security_requirement::SecurityRequirement;
pub use security_scheme::SecurityScheme;
pub use security_scheme_in_type::SecuritySchemeInType;
pub use server::Server;
pub use server_variable::ServerVariable;
pub use style_values::StyleValues;
pub use tag::{IntoTag, Tag};
pub use validation_error::{ValidationErrorDetail, ValidationErrorModel};
pub use xml::XML;

/// Prefix used by OpenAPI references to component schemas.
pub const OPENAPI3_REF_PREFIX: &str = "#/components/schemas";
/// Template deriving a component reference from a model name.
pub const OPENAPI3_REF_TEMPLATE: &str = "#/components/schemas/{model}";

/// https://spec.openapis.org/oas/v3.1.0#openapi-object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiSpec {
    pub openapi: String,
    pub info: Info,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
    pub paths: Paths,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<Vec<SecurityRequirement>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<Tag>>,
    #[serde(rename = "externalDocs", skip_serializing_if = "Option::is_none")]
    pub external_docs: Option<ExternalDocumentation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhooks: Option<BTreeMap<String, Value>>,
}

impl OpenApiSpec {
    pub fn new(info: Info) -> Self {
        Self {
            openapi: "3.1.0".to_string(),
            info,
            servers: None,
            paths: Paths::default(),
            components: None,
            security: None,
            tags: None,
            external_docs: None,
            webhooks: None,
        }
    }

    pub fn path(&mut self, path: impl Into<String>) -> &mut PathItem {
        self.paths.entry(path.into()).or_default()
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).expect("OpenAPI specification is serializable")
    }
}

/// Swagger UI OAuth 2.0 configuration, defined alongside `OpenAPISpec`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OAuthConfig {
    #[serde(rename = "clientId", skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    #[serde(rename = "clientSecret", skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    #[serde(rename = "appName", skip_serializing_if = "Option::is_none")]
    pub app_name: Option<String>,
    #[serde(rename = "scopeSeparator", skip_serializing_if = "Option::is_none")]
    pub scope_separator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<String>,
    #[serde(rename = "additionalQueryStringParams", skip_serializing_if = "Option::is_none")]
    pub additional_query_string_params: Option<BTreeMap<String, String>>,
    #[serde(rename = "useBasicAuthenticationWithAccessCodeGrant")]
    pub use_basic_authentication_with_access_code_grant: bool,
    #[serde(rename = "usePkceWithAuthorizationCodeGrant")]
    pub use_pkce_with_authorization_code_grant: bool,
}
