use std::collections::HashMap;
use std::sync::OnceLock;

use rocket::data::{Data, FromData};
use rocket::form::Form as RocketForm;
use rocket::http::Status;
use rocket::request::{self, FromRequest, Request};
use rocket::serde::json::Json;
use serde::de::{
    self,
    value::{Error as DeError, MapDeserializer, SeqDeserializer},
    DeserializeOwned, Error as DeErrorTrait, IntoDeserializer,
};
use serde::Deserialize;

// ---------------------------------------------------------------------------
// Validation helpers
// ---------------------------------------------------------------------------

/// Run validator validation on a deserialized model, turning the errors into
/// the string carried by a 422 outcome. Every guard model implements
/// `Validate` because the `JsonSchema` derive emits the impl automatically.
fn validate_model<T: validator::Validate>(value: T) -> Result<T, String> {
    validator::Validate::validate(&value).map_err(|errors| errors.to_string())?;
    Ok(value)
}

// ---------------------------------------------------------------------------
// Path
// ---------------------------------------------------------------------------

/// Path model guard produced by the HTTP method macros.
///
/// The macro rewrites dynamic segments to anonymous `<_>` placeholders and
/// records the original names in [`PathTemplate`]. The guard recovers each
/// segment's name and value, then deserializes the `(name, value)` pairs into
/// `T`.
#[derive(Debug, Clone)]
pub struct Path<T>(pub T);

#[rocket::async_trait]
impl<'r, T> FromRequest<'r> for Path<T>
where
    T: DeserializeOwned + Send + 'static + validator::Validate,
{
    type Error = String;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let route = request.route().map(|route| route.uri.path()).unwrap_or("");
        let method = request.method().as_str().to_ascii_lowercase();
        let names = segments_for(&method, route).unwrap_or(&[]);
        let pairs = extract_path_pairs(route, names, request);
        match from_path_pairs::<T>(&pairs).and_then(validate_model) {
            Ok(value) => request::Outcome::Success(Path(value)),
            Err(error) => request::Outcome::Error((Status::UnprocessableEntity, error)),
        }
    }
}

// ---------------------------------------------------------------------------
// Query
// ---------------------------------------------------------------------------

/// Query model request guard.
///
/// It parses the whole query string into `T`, so repeated keys become vectors,
/// missing fields fall back to their `#[serde(default)]` values, `#[serde(rename)]`
/// provides field aliases, and `#[serde(flatten)]` collects extra parameters.
#[derive(Debug)]
pub struct Query<T>(pub T);

#[rocket::async_trait]
impl<'r, T> FromRequest<'r> for Query<T>
where
    T: DeserializeOwned + Send + 'static + validator::Validate,
{
    type Error = String;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let query = request.uri().query().map(|item| item.as_str()).unwrap_or("");

        match from_query_string(query)
            .map_err(|error| error.to_string())
            .and_then(validate_model)
        {
            Ok(value) => request::Outcome::Success(Query(value)),
            Err(error) => request::Outcome::Error((Status::UnprocessableEntity, error)),
        }
    }
}

// ---------------------------------------------------------------------------
// Header
// ---------------------------------------------------------------------------

/// Header model request guard.
///
/// Parses all request headers into `T`, with `#[serde(rename)]` providing field
/// aliases.
#[derive(Debug)]
pub struct Header<T>(pub T);

#[rocket::async_trait]
impl<'r, T> FromRequest<'r> for Header<T>
where
    T: DeserializeOwned + Send + 'static + validator::Validate,
{
    type Error = String;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let pairs = request
            .headers()
            .iter()
            .map(|header| (header.name().as_str().to_string(), header.value().to_string()))
            .collect::<Vec<_>>();
        match from_pairs::<T>(&pairs).and_then(validate_model) {
            Ok(value) => request::Outcome::Success(Header(value)),
            Err(error) => request::Outcome::Error((Status::UnprocessableEntity, error)),
        }
    }
}

// ---------------------------------------------------------------------------
// Cookie
// ---------------------------------------------------------------------------

/// Cookie model request guard.
///
/// Every cookie becomes a deserializer entry and missing optional fields fall
/// back to their `#[serde(default)]` values.
#[derive(Debug)]
pub struct Cookie<T>(pub T);

#[rocket::async_trait]
impl<'r, T> FromRequest<'r> for Cookie<T>
where
    T: DeserializeOwned + Send + 'static + validator::Validate,
{
    type Error = String;

    async fn from_request(request: &'r Request<'_>) -> request::Outcome<Self, Self::Error> {
        let pairs = request
            .cookies()
            .iter()
            .map(|cookie| (cookie.name().to_string(), cookie.value().to_string()))
            .collect::<Vec<_>>();
        match from_pairs::<T>(&pairs).and_then(validate_model) {
            Ok(value) => request::Outcome::Success(Cookie(value)),
            Err(error) => request::Outcome::Error((Status::UnprocessableEntity, error)),
        }
    }
}

// ---------------------------------------------------------------------------
// Form
// ---------------------------------------------------------------------------

/// Multipart form model guard produced by the HTTP method macros.
///
/// Wraps Rocket's `Form<T>` guard, so handlers keep Rocket-native fields such
/// as [`rocket::fs::TempFile`]. The `JsonSchema` derive documents file fields
/// as binary strings without changing the runtime type.
#[derive(Debug)]
pub struct Form<T>(pub RocketForm<T>);

#[rocket::async_trait]
impl<'r, T> FromData<'r> for Form<T>
where
    T: rocket::form::FromForm<'r> + Send + validator::Validate,
{
    type Error = String;

    async fn from_data(request: &'r Request<'_>, data: Data<'r>) -> rocket::data::Outcome<'r, Self> {
        match RocketForm::<T>::from_data(request, data).await {
            rocket::outcome::Outcome::Success(form) => match validate_model(form.into_inner()) {
                Ok(value) => rocket::outcome::Outcome::Success(Form(RocketForm::from(value))),
                Err(error) => rocket::outcome::Outcome::Error((Status::UnprocessableEntity, error)),
            },
            rocket::outcome::Outcome::Error((status, error)) => {
                rocket::outcome::Outcome::Error((status, error.to_string()))
            }
            rocket::outcome::Outcome::Forward(status) => rocket::outcome::Outcome::Forward(status),
        }
    }
}

// ---------------------------------------------------------------------------
// Body
// ---------------------------------------------------------------------------

/// JSON body model guard produced by the HTTP method macros.
///
/// Wraps Rocket's `Json<T>` data guard and re-exposes the inner model.
#[derive(Debug, Clone)]
pub struct Body<T>(pub T);

#[rocket::async_trait]
impl<'r, T> FromData<'r> for Body<T>
where
    T: Deserialize<'r> + Send + 'static + validator::Validate,
{
    type Error = String;

    async fn from_data(request: &'r Request<'_>, data: Data<'r>) -> rocket::data::Outcome<'r, Self> {
        match <Json<T> as FromData<'r>>::from_data(request, data).await {
            rocket::outcome::Outcome::Success(json) => match validate_model(json.0) {
                Ok(value) => rocket::outcome::Outcome::Success(Body(value)),
                Err(error) => rocket::outcome::Outcome::Error((Status::UnprocessableEntity, error)),
            },
            // Model validation failures use 422; Rocket's Json guard reports
            // malformed input as 400.
            rocket::outcome::Outcome::Error((_, error)) => {
                rocket::outcome::Outcome::Error((Status::UnprocessableEntity, error.to_string()))
            }
            rocket::outcome::Outcome::Forward(status) => rocket::outcome::Outcome::Forward(status),
        }
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// The original dynamic segment names for a route whose Rocket path was
/// anonymized to `<_>` by the method macros.
///
/// Rocket requires every named dynamic segment to bind to a same-named
/// function argument, but method handlers only accept Path/Query/Form/Body
/// guards. The macros therefore anonymize dynamic segments and submit their
/// original names here so `Path<T>` can recover them at runtime.
#[doc(hidden)]
pub struct PathTemplate {
    pub method: &'static str,
    pub route: &'static str,
    pub segments: &'static [&'static str],
}

inventory::collect!(PathTemplate);

type TemplateIndex = HashMap<&'static str, Vec<(&'static str, &'static [&'static str])>>;

static PATH_TEMPLATES: OnceLock<TemplateIndex> = OnceLock::new();

fn template_index() -> &'static TemplateIndex {
    PATH_TEMPLATES.get_or_init(|| {
        let mut index: TemplateIndex = HashMap::new();
        for entry in inventory::iter::<PathTemplate> {
            index
                .entry(entry.route)
                .or_default()
                .push((entry.method, entry.segments));
        }
        index
    })
}

fn segments_for(method: &str, route: &str) -> Option<&'static [&'static str]> {
    template_index()
        .get(route)?
        .iter()
        .find(|(candidate, _)| *candidate == method)
        .map(|(_, segments)| *segments)
}

/// Deserialize a URL-encoded query string into a model.
///
/// Values sharing the same key are grouped into a sequence. The value wrapper
/// implements both `deserialize_seq` (for `Vec<T>`) and scalar deserialization
/// (first value wins).
pub fn from_query_string<T: DeserializeOwned>(query: &str) -> Result<T, DeError> {
    let pairs: Vec<(String, String)> = serde_urlencoded::from_str(query)?;
    let mut grouped: Vec<(String, QueryValues)> = Vec::new();

    for (key, value) in pairs {
        if let Some((_, values)) = grouped.iter_mut().find(|(name, _)| name == &key) {
            values.0.push(value);
        } else {
            grouped.push((key, QueryValues(vec![value])));
        }
    }

    T::deserialize(MapDeserializer::<_, DeError>::new(grouped.into_iter()))
}

struct QueryValues(Vec<String>);

impl QueryValues {
    fn first(&self) -> &str {
        self.0.first().map(String::as_str).unwrap_or("")
    }
}

impl<'de> de::Deserializer<'de> for QueryValues {
    type Error = DeError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        if self.0.len() == 1 {
            visitor.visit_string(self.0.into_iter().next().unwrap())
        } else {
            visitor.visit_seq(SeqDeserializer::new(self.0.into_iter()))
        }
    }

    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_some(self)
    }

    fn deserialize_seq<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_seq(SeqDeserializer::new(self.0.into_iter()))
    }

    fn deserialize_newtype_struct<V>(self, _name: &'static str, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_unit<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_unit()
    }

    fn deserialize_bool<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let value = self
            .first()
            .parse::<bool>()
            .map_err(|error| DeError::custom(error.to_string()))?;
        visitor.visit_bool(value)
    }

    fn deserialize_i64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let value = self
            .first()
            .parse::<i64>()
            .map_err(|error| DeError::custom(error.to_string()))?;
        visitor.visit_i64(value)
    }

    fn deserialize_u64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let value = self
            .first()
            .parse::<u64>()
            .map_err(|error| DeError::custom(error.to_string()))?;
        visitor.visit_u64(value)
    }

    fn deserialize_f64<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let value = self
            .first()
            .parse::<f64>()
            .map_err(|error| DeError::custom(error.to_string()))?;
        visitor.visit_f64(value)
    }

    fn deserialize_str<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_string(self.first().to_string())
    }

    fn deserialize_string<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        visitor.visit_string(self.first().to_string())
    }

    fn deserialize_char<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        let value = self
            .first()
            .chars()
            .next()
            .ok_or_else(|| DeError::custom("empty value for char"))?;
        visitor.visit_char(value)
    }

    fn deserialize_map<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        self.deserialize_any(visitor)
    }

    fn deserialize_enum<V>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: de::Visitor<'de>,
    {
        self.first()
            .into_deserializer()
            .deserialize_enum(name, variants, visitor)
    }

    serde::forward_to_deserialize_any! {
        i8 i16 i32 u8 u16 u32 f32 bytes byte_buf unit_struct struct identifier ignored_any tuple
        tuple_struct
    }
}

impl<'de> IntoDeserializer<'de, DeError> for QueryValues {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self::Deserializer {
        self
    }
}

/// Deserialize a list of `(name, value)` pairs into a model.
///
/// Values are URL-encoded into a query string so `from_query_string` can reuse
/// its lenient scalar/sequence deserialization.
pub fn from_pairs<T: DeserializeOwned>(pairs: &[(String, String)]) -> Result<T, String> {
    let borrowed: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let query = serde_urlencoded::to_string(&borrowed).map_err(|error| error.to_string())?;
    from_query_string(&query).map_err(|error| error.to_string())
}

/// Deserialize dynamic path segments into a model.
///
/// `pairs` holds `(segment name, raw value)` in declaration order.
pub fn from_path_pairs<T: DeserializeOwned>(pairs: &[(String, String)]) -> Result<T, String> {
    from_pairs(pairs)
}

/// Recover `(name, value)` for each anonymous dynamic segment in a route.
///
/// `Request::param(n)` indexes every non-empty routed segment (static and
/// dynamic), so the position of each `<_>` in the template is the index to
/// read. Names come from the macro-recorded [`PathTemplate`] in order.
fn extract_path_pairs(template: &str, names: &[&str], request: &Request<'_>) -> Vec<(String, String)> {
    let segments: Vec<&str> = template.split('/').filter(|part| !part.is_empty()).collect();
    let mut pairs = Vec::new();
    let mut dynamic_index = 0;

    for (index, segment) in segments.iter().enumerate() {
        let dynamic = segment
            .strip_prefix('<')
            .and_then(|part| part.strip_suffix('>'))
            .map(|part| part.trim_end_matches(".."));
        if dynamic.is_some() {
            if let (Some(name), Some(Ok(value))) = (names.get(dynamic_index), request.param::<&str>(index)) {
                pairs.push(((*name).to_string(), value.to_string()));
            }
            dynamic_index += 1;
        }
    }

    pairs
}
