use std::collections::BTreeMap;
use std::marker::PhantomData;

use rocket::serde::json::Json;
use schemars::JsonSchema;
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

use crate::{
    models::{
        Components, ExternalDocumentation, Info, IntoTag, OpenApiSpec, Operation, PathItem, Server, Tag,
        ValidationErrorModel, OPENAPI3_REF_PREFIX,
    },
    utils,
};

/// Used by the generated registration code to fill one `Operation` field from
/// an arbitrary serializable expression.
pub fn set_operation_field<T: DeserializeOwned, V: Serialize>(field: &mut Option<T>, value: V) {
    *field = serde_json::to_value(value)
        .ok()
        .and_then(|value| serde_json::from_value(value).ok());
}

/// Response definitions for one operation or for the whole document.
///
/// Descriptions become plain response objects, model types register a component
/// schema and reference it, and raw JSON values are passed through unchanged.
#[derive(Debug, Clone, Default)]
pub struct ResponseDefinitions {
    pub responses: BTreeMap<String, Value>,
    pub schemas: BTreeMap<String, Value>,
}

impl ResponseDefinitions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a response with an explicit description and no content.
    pub fn description(mut self, status: impl Into<String>, description: impl Into<String>) -> Self {
        self.responses
            .insert(status.into(), json!({ "description": description.into() }));
        self
    }

    /// Add a JSON response whose schema is `T`, registering `T` in components.
    pub fn model<T: JsonSchema + 'static>(mut self, status: impl Into<String>, description: impl Into<String>) -> Self {
        let schema = utils::model_schema::<T>();
        let name = schema
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| T::schema_name().into_owned());
        self.schemas.insert(name.clone(), schema);
        self.responses.insert(
            status.into(),
            json!({
                "description": description.into(),
                "content": {
                    "application/json": {
                        "schema": { "$ref": format!("{OPENAPI3_REF_PREFIX}/{name}") }
                    }
                }
            }),
        );
        self
    }

    /// Add a response from an arbitrary JSON object.
    pub fn raw(mut self, status: impl Into<String>, value: Value) -> Self {
        self.responses.insert(status.into(), value);
        self
    }
}

impl From<Value> for ResponseDefinitions {
    fn from(value: Value) -> Self {
        let responses = value.as_object().cloned().unwrap_or_default().into_iter().collect();
        Self {
            responses,
            schemas: BTreeMap::new(),
        }
    }
}

impl From<BTreeMap<String, Value>> for ResponseDefinitions {
    fn from(responses: BTreeMap<String, Value>) -> Self {
        Self {
            responses,
            schemas: BTreeMap::new(),
        }
    }
}

/// Apply response definitions to one operation and return schemas to register.
#[doc(hidden)]
pub fn set_responses(operation: &mut Operation, definitions: ResponseDefinitions) -> BTreeMap<String, Value> {
    operation.responses = Some(definitions.responses);
    definitions.schemas
}

/// Bundles the hidden collectors passed by generated registration code.
#[doc(hidden)]
pub struct OperationCollectors<FC> {
    pub form: FC,
    pub response_schemas: BTreeMap<String, Value>,
}

impl<FC> OperationCollectors<FC> {
    pub fn new(form: FC, response_schemas: BTreeMap<String, Value>) -> Self {
        Self { form, response_schemas }
    }
}

/// Type-level switch for optional form-body documentation in [`OpenAPI::register`].
///
/// Form models carry a lifetime (`TempFile<'r>`), so they cannot use the
/// `'static` [`TypeId`] sentinel used for the other categories. Implementors
/// are supplied by the method macros: [`NoForm`] for handlers without a form,
/// [`WithForm`] otherwise.
#[doc(hidden)]
pub trait FormCollector {
    fn collect(self, operation: &mut Operation) -> BTreeMap<String, Value>;
}

/// No form-body guard on the handler.
#[doc(hidden)]
pub struct NoForm;

impl FormCollector for NoForm {
    fn collect(self, _operation: &mut Operation) -> BTreeMap<String, Value> {
        BTreeMap::new()
    }
}

/// A `Form<T>` guard on the handler; `T` supplies the multipart schema.
#[doc(hidden)]
pub struct WithForm<F>(PhantomData<F>);

impl<F> WithForm<F> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<F> Default for WithForm<F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<F: JsonSchema> FormCollector for WithForm<F> {
    fn collect(self, operation: &mut Operation) -> BTreeMap<String, Value> {
        utils::collect_form::<F>(operation)
    }
}

/// Internal registration entry emitted by `#[get]`.
/// Hidden from the public API: callers only ever see [`OpenAPI`].
#[doc(hidden)]
pub struct Registrar(fn(&mut OpenAPI));

#[doc(hidden)]
impl Registrar {
    pub const fn new(register: fn(&mut OpenAPI)) -> Self {
        Self(register)
    }
}

inventory::collect!(Registrar);

/// The single public object of this crate: an OpenAPI 3.1 document built from
/// an [`OpenApiSpec`]. Every `#[get]` operation is collected on construction.
///
/// ```
/// use rocket_openapi::{Info, OpenAPI, Tag};
/// let info = Info {
///     title: "Pet Store".into(),
///     version: "1.0.0".into(),
///     ..Default::default()
/// };
/// let api = OpenAPI::new()
///     .info(info)
///     .tags([Tag {
///         name: "pets".into(),
///         description: Some("Pet operations".into()),
///         ..Default::default()
///     }]);
/// assert_eq!(api.spec().openapi, "3.1.0");
/// assert_eq!(api.spec().info.title, "Pet Store");
/// ```
#[derive(Debug, Clone)]
pub struct OpenAPI {
    spec: OpenApiSpec,
    document: Value,
    responses: BTreeMap<String, Value>,
    response_schemas: BTreeMap<String, Value>,
    validation_error_status: String,
    validation_error_model: String,
}

impl OpenAPI {
    /// Build an empty document and merge every operation registered through
    /// `#[get]`.
    pub fn new() -> Self {
        let info = Info {
            title: "Rocket OpenAPI".into(),
            version: "1.0.0".into(),
            ..Default::default()
        };
        let mut spec = OpenApiSpec::new(info);

        // Register the schema referenced by the injected 422 response so
        // validators can resolve the `$ref`. Rocket's default catcher emits a
        // single JSON error object when the client accepts JSON.
        let schema = utils::model_schema::<ValidationErrorModel>();
        let name = schema_name::<ValidationErrorModel>(&schema);
        spec.components
            .get_or_insert_with(Components::default)
            .extend_schemas([(name.clone(), schema.clone())]);

        let document = spec.to_value();
        let mut api = Self {
            spec,
            document,
            responses: BTreeMap::new(),
            response_schemas: BTreeMap::from([(name.clone(), schema)]),
            validation_error_status: "422".to_string(),
            validation_error_model: name,
        };
        api.collect_registered();
        api
    }

    /// Set the whole `info` object.
    pub fn info(mut self, info: Info) -> Self {
        self.spec.info = info;
        self.rebuild();
        self
    }

    /// Set the document's top-level `tags`.
    pub fn tags<I, T>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<Tag>,
    {
        let tags: Vec<Tag> = tags.into_iter().map(Into::into).collect();
        if !tags.is_empty() {
            self.spec.tags = Some(tags);
        }
        self.rebuild();
        self
    }

    /// Set the document-level servers.
    pub fn servers<I>(mut self, servers: I) -> Self
    where
        I: IntoIterator<Item = Server>,
    {
        let servers: Vec<Server> = servers.into_iter().collect();
        if !servers.is_empty() {
            self.spec.servers = Some(servers);
        }
        self.rebuild();
        self
    }

    /// Set the document-level external documentation.
    pub fn external_docs(mut self, docs: ExternalDocumentation) -> Self {
        self.spec.external_docs = Some(docs);
        self.rebuild();
        self
    }

    /// Merge document-wide responses into every operation.
    ///
    /// Route-level definitions already collected by the macros win on key
    /// conflicts.
    pub fn responses(mut self, definitions: impl Into<ResponseDefinitions>) -> Self {
        let definitions = definitions.into();
        let schemas = definitions.schemas;
        self.response_schemas.extend(schemas.clone());
        self.spec
            .components
            .get_or_insert_with(Components::default)
            .extend_schemas(schemas);

        for (status, response) in definitions.responses {
            self.responses.insert(status.clone(), response.clone());
            for operation in Self::operations_mut(&mut self.spec) {
                operation
                    .responses
                    .get_or_insert_with(BTreeMap::new)
                    .entry(status.clone())
                    .or_insert_with(|| response.clone());
            }
        }
        self.rebuild();
        self
    }

    /// Replace the model referenced by the validation-error response.
    ///
    /// The default is [`ValidationErrorModel`], matching Rocket's default catcher.
    /// Use this when a custom catcher emits a different error shape.
    pub fn validation_error_model<T: JsonSchema + 'static>(mut self) -> Self {
        let schema = utils::model_schema::<T>();
        let name = schema_name::<T>(&schema);
        let previous = self.validation_error_model.clone();

        self.response_schemas.remove(&previous);
        self.response_schemas.insert(name.clone(), schema.clone());
        let components = self.spec.components.get_or_insert_with(Components::default);
        if let Some(schemas) = components.schemas.as_mut() {
            schemas.remove(&previous);
        }
        components.extend_schemas([(name.clone(), schema)]);

        let old_ref = format!("{OPENAPI3_REF_PREFIX}/{previous}");
        let new_ref = format!("{OPENAPI3_REF_PREFIX}/{name}");
        for operation in Self::operations_mut(&mut self.spec) {
            if let Some(responses) = operation.responses.as_mut() {
                if let Some(response) = responses.get_mut(&self.validation_error_status) {
                    replace_ref(response, &old_ref, &new_ref);
                }
            }
        }
        self.validation_error_model = name;
        self.rebuild();
        self
    }

    /// Change the status code used for the injected validation-error response.
    pub fn validation_error_status(mut self, status: impl Into<String>) -> Self {
        let previous = self.validation_error_status.clone();
        let current = status.into();
        for operation in Self::operations_mut(&mut self.spec) {
            if let Some(responses) = operation.responses.as_mut() {
                if let Some(response) = responses.remove(&previous) {
                    responses.insert(current.clone(), response);
                }
            }
        }
        self.validation_error_status = current;
        self.rebuild();
        self
    }

    /// Register a model schema for manually supplied requestBody/response JSON.
    pub fn register_schema<T: JsonSchema + 'static>(mut self) -> Self {
        let schema = utils::model_schema::<T>();
        let name = schema_name::<T>(&schema);
        self.response_schemas.insert(name.clone(), schema.clone());
        self.spec
            .components
            .get_or_insert_with(Components::default)
            .extend_schemas([(name, schema)]);
        self.rebuild();
        self
    }

    /// Read the underlying document model.
    pub fn spec(&self) -> &OpenApiSpec {
        &self.spec
    }

    /// Register a GET operation at runtime.
    /// `Q` is the query model (use `()` when the handler has no query), and
    /// `name` is the operation name used to derive `operationId` when the
    /// operation does not set one explicitly.
    ///
    /// ```
    /// use rocket_openapi::{OpenAPI, Operation};
    /// let mut api = OpenAPI::new();
    /// api.get::<(), _, _>(
    ///     "/health",
    ///     "health",
    ///     Operation {
    ///         summary: Some("Health check".into()),
    ///         ..Default::default()
    ///     },
    ///     ["system"],
    /// );
    /// assert_eq!(
    ///     api.as_value()["paths"]["/health"]["get"]["operationId"],
    ///     "health_health_get"
    /// );
    /// ```
    pub fn get<Q, I, T>(
        &mut self,
        path: impl Into<String>,
        name: impl AsRef<str>,
        operation: Operation,
        tags: I,
    ) -> &mut Self
    where
        Q: JsonSchema + 'static,
        I: IntoIterator<Item = T>,
        T: IntoTag,
    {
        self.register::<(), (), (), Q, (), NoForm, _, _>(
            "get",
            path,
            name,
            operation,
            OperationCollectors::new(NoForm, BTreeMap::new()),
            tags,
        )
    }

    /// Register an operation for an arbitrary HTTP method.
    ///
    /// `P`, `Q`, and `B` are the path, query, and body models; pass `()` for
    /// any category the handler does not use. `form` is a [`FormCollector`]
    /// switch supplied by the macro. This is the single runtime entry point
    /// used by every generated method macro.
    pub fn register<H, C, P, Q, B, FC, I, T>(
        &mut self,
        method: &str,
        path: impl Into<String>,
        name: impl AsRef<str>,
        mut operation: Operation,
        collectors: OperationCollectors<FC>,
        tags: I,
    ) -> &mut Self
    where
        H: JsonSchema + 'static,
        C: JsonSchema + 'static,
        P: JsonSchema + 'static,
        Q: JsonSchema + 'static,
        B: JsonSchema + 'static,
        FC: FormCollector,
        I: IntoIterator<Item = T>,
        T: IntoTag,
    {
        let OperationCollectors { form, response_schemas } = collectors;
        let path = path.into();

        if operation.operation_id.is_none() {
            operation.operation_id = Some(utils::operation_id_for_path(
                name.as_ref(),
                &utils::path_placeholder(&path),
                method,
            ));
        }

        let tag_definitions: Vec<Tag> = tags.into_iter().map(IntoTag::into_tag).collect();
        if !tag_definitions.is_empty() {
            operation.tags = Some(tag_definitions.iter().map(|tag| tag.name.clone()).collect());
            for tag in tag_definitions {
                let document_tags = self.spec.tags.get_or_insert_with(Vec::new);
                match document_tags.iter_mut().find(|existing| existing.name == tag.name) {
                    Some(existing) => {
                        if existing.description.is_none() {
                            existing.description = tag.description;
                        }
                        if existing.external_docs.is_none() {
                            existing.external_docs = tag.external_docs;
                        }
                    }
                    None => document_tags.push(tag),
                }
            }
        }

        if operation.tags.as_ref().is_none_or(|tags| tags.is_empty()) {
            operation.tags = Some(vec!["default".to_string()]);
        }

        let mut components_schemas = self.response_schemas.clone();
        components_schemas.extend(response_schemas);
        if std::any::TypeId::of::<H>() != std::any::TypeId::of::<()>() {
            components_schemas.extend(utils::collect_header::<H>(&mut operation));
        }
        if std::any::TypeId::of::<C>() != std::any::TypeId::of::<()>() {
            components_schemas.extend(utils::collect_cookie::<C>(&mut operation));
        }
        if std::any::TypeId::of::<P>() != std::any::TypeId::of::<()>() {
            components_schemas.extend(utils::collect_path::<P>(&mut operation));
        }
        if std::any::TypeId::of::<Q>() != std::any::TypeId::of::<()>() {
            components_schemas.extend(utils::collect_query::<Q>(&mut operation));
        }
        // An explicit `request_body` overrides inference from Body/Form.
        if operation.request_body.is_none() {
            components_schemas.extend(form.collect(&mut operation));
            if std::any::TypeId::of::<B>() != std::any::TypeId::of::<()>() {
                components_schemas.extend(utils::collect_body::<B>(&mut operation));
            }
        }

        let mut responses = operation.responses.take().unwrap_or_default();
        for (status, response) in &self.responses {
            responses.entry(status.clone()).or_insert_with(|| response.clone());
        }
        responses
            .entry(self.validation_error_status.clone())
            .or_insert_with(|| {
                json!({
                    "description": "Unprocessable Entity",
                    "content": {
                        "application/json": {
                            "schema": {
                                "$ref": format!(
                                    "{OPENAPI3_REF_PREFIX}/{}",
                                    self.validation_error_model
                                )
                            }
                        }
                    }
                })
            });
        operation.responses = Some(responses);

        self.spec.path(utils::path_placeholder(&path)).set(method, operation);
        if !components_schemas.is_empty() {
            self.spec
                .components
                .get_or_insert_with(Components::default)
                .extend_schemas(components_schemas);
        }

        self.rebuild();
        self
    }

    /// Mutate fields of the document model directly and refresh the JSON.
    pub fn with_spec<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut OpenApiSpec),
    {
        f(&mut self.spec);
        self.rebuild();
        self
    }

    pub fn as_value(&self) -> &Value {
        &self.document
    }

    fn collect_registered(&mut self) {
        for entry in inventory::iter::<Registrar> {
            (entry.0)(self);
        }
    }

    fn rebuild(&mut self) {
        self.document = self.spec.to_value();
    }
}

impl Default for OpenAPI {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for registering an [`OpenAPI`] document on a Rocket builder.
///
/// Normal use goes through `#[openapi]`; this trait is the manual fallback
/// for callers that build a `Rocket<Build>` outside an attribute macro.
pub trait OpenApiRegister {
    /// Manage `api` and mount the `/openapi` index, `/openapi/openapi.json`,
    /// plus `/openapi/swagger` and `/openapi/redoc` when their features are on.
    fn openapi(self, api: OpenAPI) -> Self;
}

impl OpenApiRegister for rocket::Rocket<rocket::Build> {
    fn openapi(self, api: OpenAPI) -> Self {
        self.manage(api).mount("/", crate::openapi_routes!())
    }
}

fn schema_name<T: JsonSchema + 'static>(schema: &Value) -> String {
    schema
        .get("title")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| T::schema_name().into_owned())
}

fn replace_ref(value: &mut Value, old: &str, new: &str) {
    let Ok(mut text) = serde_json::to_string(value) else {
        return;
    };
    if !text.contains(old) {
        return;
    }
    text = text.replace(old, new);
    if let Ok(replaced) = serde_json::from_str(&text) {
        *value = replaced;
    }
}

impl OpenAPI {
    fn operations_mut(spec: &mut OpenApiSpec) -> Vec<&mut Operation> {
        fn collect(item: &mut PathItem) -> Vec<&mut Operation> {
            [
                item.get.as_mut(),
                item.put.as_mut(),
                item.post.as_mut(),
                item.delete.as_mut(),
                item.options.as_mut(),
                item.head.as_mut(),
                item.patch.as_mut(),
                item.trace.as_mut(),
            ]
            .into_iter()
            .flatten()
            .collect()
        }

        spec.paths.values_mut().flat_map(collect).collect()
    }
}

/// Rocket handler exposing the generated document as JSON.
pub fn openapi_json(doc: &rocket::State<OpenAPI>) -> Json<Value> {
    Json(doc.as_value().clone())
}
