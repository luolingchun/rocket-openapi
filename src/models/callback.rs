use std::collections::BTreeMap;

use super::PathItem;

/// A map of possible out-of band callbacks related to the parent operation.
pub type Callback = BTreeMap<String, PathItem>;
