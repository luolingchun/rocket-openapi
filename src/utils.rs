use std::collections::BTreeMap;

use schemars::{JsonSchema, SchemaGenerator};
use serde_json::Value;

use crate::models::{Encoding, MediaType, Operation, Parameter, ParameterInType, RequestBody, OPENAPI3_REF_PREFIX};

/// Generate a JSON schema for `T` in OpenAPI 3.1 form (without `$schema`).
pub fn model_schema<T: JsonSchema + ?Sized>() -> Value {
    let generator = SchemaGenerator::default();
    let mut schema = generator.into_root_schema_for::<T>().to_value();
    if let Some(object) = schema.as_object_mut() {
        object.remove("$schema");
    }
    rewrite_refs(&mut schema, "#/$defs/", &format!("{OPENAPI3_REF_PREFIX}/"));
    schema
}

/// Rewrite every `$ref` prefix in a JSON value.
pub fn rewrite_refs(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reference)) = map.get_mut("$ref") {
                if reference.starts_with(from) {
                    let replaced = format!("{to}{}", &reference[from.len()..]);
                    *reference = replaced;
                }
            }
            for nested in map.values_mut() {
                rewrite_refs(nested, from, to);
            }
        }
        Value::Array(items) => {
            for nested in items {
                rewrite_refs(nested, from, to);
            }
        }
        _ => {}
    }
}

/// Collect query parameters from a model's JSON schema.
pub fn collect_query<Q: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<Q>();

    collect_parameters(operation, &root, ParameterInType::Query, |name, required| {
        required.iter().any(|item| item.as_str() == Some(name))
    })
}

/// Collect header parameters from a model's JSON schema.
pub fn collect_header<H: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<H>();

    collect_parameters(operation, &root, ParameterInType::Header, |name, required| {
        required.iter().any(|item| item.as_str() == Some(name))
    })
}

/// Collect cookie parameters from a model's JSON schema.
pub fn collect_cookie<C: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<C>();

    collect_parameters(operation, &root, ParameterInType::Cookie, |name, required| {
        required.iter().any(|item| item.as_str() == Some(name))
    })
}

/// Collect path parameters from a model's JSON schema. Path parameters are
/// always required.
pub fn collect_path<P: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<P>();

    collect_parameters(operation, &root, ParameterInType::Path, |_, _| true)
}

/// Shared parameter collection used by `collect_query` and `collect_path`.
fn collect_parameters(
    operation: &mut Operation,
    root: &Value,
    param_in: ParameterInType,
    is_required: impl Fn(&str, &[Value]) -> bool,
) -> BTreeMap<String, Value> {
    let properties = root
        .get("properties")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let required = root
        .get("required")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    for (name, property) in properties {
        let mut parameter = Parameter::new(name.clone(), param_in)
            .required(is_required(name.as_str(), &required))
            .schema(property.clone());

        if let Some(value) = property.get("description").and_then(Value::as_str) {
            parameter.description = Some(value.to_string());
        }
        if let Some(value) = property.get("deprecated").and_then(Value::as_bool) {
            parameter.deprecated = Some(value);
        }
        if let Some(value) = property.get("example") {
            parameter.example = Some(value.clone());
        }
        if let Some(value) = property.get("examples") {
            parameter.examples = Some(value.clone());
        }

        operation.parameters.get_or_insert_with(Vec::new).push(parameter);
    }

    collect_definitions(root)
}

/// Collect `$defs` from a root schema into component schemas.
fn collect_definitions(root: &Value) -> BTreeMap<String, Value> {
    let mut components_schemas = BTreeMap::new();
    if let Some(definitions) = root
        .get("$defs")
        .or_else(|| root.get("definitions"))
        .and_then(Value::as_object)
    {
        for (name, schema) in definitions {
            components_schemas.insert(name.clone(), schema.clone());
        }
    }
    components_schemas
}

/// Collect a JSON request body from a model.
///
/// The model schema is registered under its schema title and referenced through
/// `$ref`, with nested definitions copied into the component schemas.
pub fn collect_body<B: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<B>();

    let title = root
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| "Body".to_string());
    let reference = format!("{OPENAPI3_REF_PREFIX}/{title}");

    let mut content = BTreeMap::new();
    content.insert(
        "application/json".to_string(),
        MediaType {
            media_type_schema: Some(serde_json::json!({ "$ref": reference })),
            ..Default::default()
        },
    );
    operation.request_body = Some(
        serde_json::to_value(RequestBody {
            content,
            required: Some(true),
            ..Default::default()
        })
        .expect("request body is serializable"),
    );

    let mut components_schemas = collect_definitions(&root);
    components_schemas.insert(title, root);
    components_schemas
}

/// Collect a multipart form body from a model.
///
/// The model schema is registered under its schema title and referenced through
/// `$ref`. Array fields get `style=form, explode=true` encoding.
pub fn collect_form<F: JsonSchema + ?Sized>(operation: &mut Operation) -> BTreeMap<String, Value> {
    let root = model_schema::<F>();

    let title = root
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| "Form".to_string());
    let reference = format!("{OPENAPI3_REF_PREFIX}/{title}");

    let mut encoding = BTreeMap::new();
    if let Some(properties) = root.get("properties").and_then(Value::as_object) {
        for (name, property) in properties {
            if property.get("type").and_then(Value::as_str) == Some("array") {
                encoding.insert(
                    name.clone(),
                    Encoding {
                        style: Some("form".to_string()),
                        explode: Some(true),
                        ..Default::default()
                    },
                );
            }
        }
    }

    let mut media_type = MediaType {
        media_type_schema: Some(serde_json::json!({ "$ref": reference })),
        ..Default::default()
    };
    if !encoding.is_empty() {
        media_type.encoding = Some(encoding);
    }

    let mut content = BTreeMap::new();
    content.insert("multipart/form-data".to_string(), media_type);
    operation.request_body = Some(
        serde_json::to_value(RequestBody {
            content,
            required: Some(true),
            ..Default::default()
        })
        .expect("request body is serializable"),
    );

    let mut components_schemas = collect_definitions(&root);
    components_schemas.insert(title, root);
    components_schemas
}

/// Build a stable operation id from the route name, path and method.
pub fn operation_id_for_path(name: &str, path: &str, method: &str) -> String {
    let raw = format!("{name}{path}");
    let mut result: String = raw
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    result.push('_');
    result.push_str(&method.to_ascii_lowercase());
    result
}

pub fn path_placeholder(path: impl AsRef<str>) -> String {
    path.as_ref().replace('<', "{").replace('>', "}")
}
