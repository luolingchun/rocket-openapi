use serde::{Deserialize, Serialize};

use super::ExternalDocumentation;

/// https://spec.openapis.org/oas/v3.1.0#tag-object
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "externalDocs", skip_serializing_if = "Option::is_none")]
    pub external_docs: Option<ExternalDocumentation>,
}

impl Tag {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn external_docs(mut self, docs: ExternalDocumentation) -> Self {
        self.external_docs = Some(docs);
        self
    }
}

/// A value that can be used as a tag on an operation.
///
/// A bare string becomes a name-only `Tag`, while a full [`Tag`] carries its
/// description and external docs into the document's top-level `tags` array.
pub trait IntoTag {
    fn into_tag(self) -> Tag;
}

impl IntoTag for Tag {
    fn into_tag(self) -> Tag {
        self
    }
}

impl IntoTag for &Tag {
    fn into_tag(self) -> Tag {
        self.clone()
    }
}

impl IntoTag for String {
    fn into_tag(self) -> Tag {
        Tag::new(self)
    }
}

impl IntoTag for &str {
    fn into_tag(self) -> Tag {
        Tag::new(self)
    }
}

impl IntoTag for &String {
    fn into_tag(self) -> Tag {
        Tag::new(self.as_str())
    }
}

impl From<&str> for Tag {
    fn from(value: &str) -> Self {
        Tag::new(value)
    }
}

impl From<String> for Tag {
    fn from(value: String) -> Self {
        Tag::new(value)
    }
}
