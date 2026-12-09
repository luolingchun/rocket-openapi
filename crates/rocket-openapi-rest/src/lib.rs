use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, parse_quote,
    visit_mut::VisitMut,
    Data, DeriveInput, Expr, Fields, FnArg, GenericArgument, Ident, ItemFn, Lifetime, Lit, LitStr, Pat, PatType,
    PathArguments, Token, Type,
};

/// Attach an OpenAPI document to a function returning a Rocket builder.
///
/// The optional argument is an expression producing the document; by default
/// `OpenAPI::new()` is used. Place this attribute above Rocket's native
/// `#[launch]` on the launch function, or use it alone on helpers such as
/// `fn app() -> Rocket<Build>`.
///
/// ```ignore
/// #[openapi(OpenAPI::new().info(info()))]
/// fn app() -> rocket::Rocket<rocket::Build> {
///     rocket::build().mount("/", rocket::routes![get_book])
/// }
/// ```
#[proc_macro_attribute]
pub fn openapi(args: TokenStream, item: TokenStream) -> TokenStream {
    let api = if args.is_empty() {
        parse_quote!(::rocket_openapi::OpenAPI::new())
    } else {
        parse_macro_input!(args as Expr)
    };
    let mut function = parse_macro_input!(item as ItemFn);
    let body = &function.block;
    *function.block = parse_quote!({
        let __rocket_openapi_build = #body;
        ::rocket_openapi::OpenApiRegister::openapi(__rocket_openapi_build, #api)
    });
    quote!(#function).into()
}

/// Collect a Rocket GET route and its OpenAPI operation in one declaration.
///
/// Named arguments mirror the runtime `OpenAPI::get` API: `name`, `tags`,
/// `summary`, `description`, `external_docs`, `operation_id`, `deprecated`,
/// `security`, `servers`, `responses`, `doc_ui` and `query` (used to override
/// the model inferred from `Query<T>`).
#[proc_macro_attribute]
pub fn get(args: TokenStream, item: TokenStream) -> TokenStream {
    expand("get", args, item)
}

/// Collect a Rocket POST route and its OpenAPI operation in one declaration.
#[proc_macro_attribute]
pub fn post(args: TokenStream, item: TokenStream) -> TokenStream {
    expand("post", args, item)
}

/// Collect a Rocket PUT route and its OpenAPI operation in one declaration.
#[proc_macro_attribute]
pub fn put(args: TokenStream, item: TokenStream) -> TokenStream {
    expand("put", args, item)
}

/// Collect a Rocket PATCH route and its OpenAPI operation in one declaration.
#[proc_macro_attribute]
pub fn patch(args: TokenStream, item: TokenStream) -> TokenStream {
    expand("patch", args, item)
}

/// Collect a Rocket DELETE route and its OpenAPI operation in one declaration.
#[proc_macro_attribute]
pub fn delete(args: TokenStream, item: TokenStream) -> TokenStream {
    expand("delete", args, item)
}

/// Derive `schemars::JsonSchema` for an OpenAPI model.
///
/// This is the single schema derive for every guard: Body, Query, Path,
/// Header, Cookie and Form. It reuses schemars' own derive so all field and
/// container attributes keep their usual meaning. Fields typed
/// `TempFile<'_>` or `Vec<TempFile<'_>>` become inline binary schemas, so
/// handlers can keep Rocket's native upload type.
///
/// `#[validate(...)]` rules are read by schemars directly and become JSON
/// Schema constraints. The same rules also drive runtime validation: this
/// derive emits a `validator::Validate` impl for the model, delegating to a
/// shadow struct whose fields are references. Handlers keep the plain
/// `Query<T>` / `Body<T>` guards and invalid input is rejected with 422.
#[proc_macro_derive(JsonSchema, attributes(schemars, serde, validate))]
pub fn derive_json_schema(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match expand_json_schema(&input) {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

fn expand_json_schema(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    // Clone the whole input as a shadow type. Every attribute is kept verbatim
    // except `derive` (replaced by schemars' own) and the model name is
    // restored via `#[schemars(rename)]`. Upload fields are swapped for marker
    // types through `#[schemars(with)]`. Deriving schemars on the shadow gives
    // full attribute support (rename, skip, flatten, doc comments, validate
    // rules, etc.) without reimplementing any of it. This works uniformly for
    // named structs, tuple/newtype structs and enums.
    let name_str = input.ident.to_string();
    let mut shadow = input.clone();
    shadow.ident = format_ident!("__RocketOpenApiShadow{}", input.ident);
    shadow.attrs.retain(|attr| !is_derive(attr));
    shadow.attrs.push(parse_quote!(#[schemars(rename = #name_str)]));
    rewrite_data(&mut shadow.data);

    let ident = &input.ident;
    let shadow_ident = &shadow.ident;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let touch_impl = expand_touch_impl(input);
    let validate_impl = expand_validate_impl(input);

    Ok(quote! {
        const _: () = {
            #[derive(::schemars::JsonSchema)]
            #[allow(dead_code)]
            #shadow

            #[automatically_derived]
            impl #impl_generics ::schemars::JsonSchema for #ident #ty_generics #where_clause {
                fn schema_name() -> ::std::borrow::Cow<'static, str> {
                    <#shadow_ident #ty_generics as ::schemars::JsonSchema>::schema_name()
                }

                fn json_schema(
                    generator: &mut ::schemars::SchemaGenerator,
                ) -> ::schemars::Schema {
                    <#shadow_ident #ty_generics as ::schemars::JsonSchema>::json_schema(generator)
                }
            }

            #touch_impl
            #validate_impl
        };
    })
}

/// Emit a `validator::Validate` impl by delegating to a shadow struct whose
/// fields are references. This keeps rule parsing in validator's own derive
/// (length, range, regex, custom, nested, ...) instead of reimplementing it.
///
/// Only named structs can carry field rules. Enums, newtypes and tuple structs
/// get a no-op impl so every model satisfies the guards uniformly.
fn expand_validate_impl(input: &DeriveInput) -> proc_macro2::TokenStream {
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let noop = || {
        quote! {
            #[automatically_derived]
            impl #impl_generics ::validator::Validate for #ident #ty_generics #where_clause {
                fn validate(&self) -> ::std::result::Result<(), ::validator::ValidationErrors> {
                    ::core::result::Result::Ok(())
                }
            }
        }
    };

    let Data::Struct(data) = &input.data else {
        return noop();
    };
    let Fields::Named(_) = &data.fields else {
        return noop();
    };

    let lifetime = Lifetime::new("'__rocket_openapi_validate", proc_macro2::Span::call_site());
    let mut shadow = input.clone();
    shadow.ident = format_ident!("__RocketOpenApiValidate{}", ident);
    // Keep only `validate` container attributes; schemars/serde attributes are
    // meaningless to validator's derive and may reference unknown helpers.
    shadow.attrs.retain(|attr| attr.path().is_ident("validate"));
    shadow.attrs.push(parse_quote!(#[allow(dead_code)]));
    shadow.attrs.push(parse_quote!(#[allow(non_snake_case)]));
    shadow.attrs.push(parse_quote!(#[derive(::validator::Validate)]));
    // Add the borrow lifetime to the shadow so reference fields stay valid.
    shadow.generics.params.insert(0, parse_quote!(#lifetime));
    // Rewrite every field to a reference and keep only validation attributes.
    if let Data::Struct(shadow_struct) = &mut shadow.data {
        if let Fields::Named(fields) = &mut shadow_struct.fields {
            for field in &mut fields.named {
                field.attrs.retain(|attr| attr.path().is_ident("validate"));
                let ty = &field.ty;
                field.ty = parse_quote!(&#lifetime #ty);
            }
        }
    }

    let shadow_ident = &shadow.ident;
    let Fields::Named(original_fields) = &data.fields else {
        return noop();
    };
    let names: Vec<Ident> = original_fields
        .named
        .iter()
        .filter_map(|field| field.ident.clone())
        .collect();
    quote! {
        const _: () = {
            #shadow

            #[automatically_derived]
            impl #impl_generics ::validator::Validate for #ident #ty_generics #where_clause {
                fn validate(&self) -> ::std::result::Result<(), ::validator::ValidationErrors> {
                    let shadow = #shadow_ident {
                        #(#names: &self.#names),*
                    };
                    ::validator::Validate::validate(&shadow)
                }
            }
        };
    }
}

/// The schema derive reads fields through a shadow type, so the original
/// fields would otherwise look unused. Generate a hidden inherent method that
/// borrows every field, keeping `dead_code` warnings inside the macro output.
fn expand_touch_impl(input: &DeriveInput) -> proc_macro2::TokenStream {
    let ident = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let body = match &input.data {
        syn::Data::Struct(data) => touch_fields(&quote!(Self), &data.fields),
        syn::Data::Enum(data) => {
            let arms = data.variants.iter().map(|variant| {
                let variant_ident = &variant.ident;
                match &variant.fields {
                    Fields::Named(fields) => {
                        let names = named_bindings(fields);
                        quote! {
                            Self::#variant_ident { #(#names),* } => {
                                #(let _ = #names;)*
                            }
                        }
                    }
                    Fields::Unnamed(fields) => {
                        let names = tuple_bindings(fields.unnamed.len());
                        quote! {
                            Self::#variant_ident(#(#names),*) => {
                                #(let _ = #names;)*
                            }
                        }
                    }
                    Fields::Unit => quote! { Self::#variant_ident => {} },
                }
            });
            quote! { match self { #(#arms),* } }
        }
        syn::Data::Union(_) => quote! { let _ = self; },
    };

    quote! {
        impl #impl_generics #ident #ty_generics #where_clause {
            #[doc(hidden)]
            pub fn __rocket_openapi_fields(&self) {
                #body
            }
        }
    }
}

fn touch_fields(path: &proc_macro2::TokenStream, fields: &Fields) -> proc_macro2::TokenStream {
    match fields {
        Fields::Named(fields) => {
            let names = named_bindings(fields);
            quote! {
                let #path { #(#names),* } = self;
                #(let _ = #names;)*
            }
        }
        Fields::Unnamed(fields) => {
            let names = tuple_bindings(fields.unnamed.len());
            quote! {
                let #path(#(#names),*) = self;
                #(let _ = #names;)*
            }
        }
        Fields::Unit => quote! { let _ = self; },
    }
}

fn named_bindings(fields: &syn::FieldsNamed) -> Vec<Ident> {
    fields.named.iter().filter_map(|field| field.ident.clone()).collect()
}

fn tuple_bindings(len: usize) -> Vec<Ident> {
    (0..len)
        .map(|index| format_ident!("__rocket_openapi_field_{}", index))
        .collect()
}

/// Replace upload field types in every struct/enum field with inline schema
/// markers via `#[schemars(with)]`, keeping all other fields untouched.
fn rewrite_data(data: &mut syn::Data) {
    match data {
        syn::Data::Struct(data) => rewrite_fields(&mut data.fields),
        syn::Data::Enum(data) => {
            for variant in &mut data.variants {
                rewrite_fields(&mut variant.fields);
            }
        }
        syn::Data::Union(_) => {}
    }
}

fn rewrite_fields(fields: &mut Fields) {
    let all = match fields {
        Fields::Named(fields) => fields.named.iter_mut().collect::<Vec<_>>(),
        Fields::Unnamed(fields) => fields.unnamed.iter_mut().collect::<Vec<_>>(),
        Fields::Unit => Vec::new(),
    };
    for field in all {
        // Rocket-only helper attributes (`field`) belong to the FromForm
        // derive and are unknown to schemars on the shadow type.
        field.attrs.retain(|attr| !attr.path().is_ident("field"));
        let ty = &field.ty;
        if is_temp_file(ty) {
            field.ty = parse_quote!(::core::marker::PhantomData<#ty>);
            field.attrs.push(parse_quote!(
                #[schemars(with = "::rocket_openapi::UploadFile")]
            ));
        } else if is_vec_temp_file(ty) {
            field.ty = parse_quote!(::core::marker::PhantomData<#ty>);
            field.attrs.push(parse_quote!(
                #[schemars(with = "::rocket_openapi::BinaryFiles")]
            ));
        }
    }
}

fn is_derive(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("derive")
}

fn type_segment(ty: &Type) -> Option<&syn::PathSegment> {
    let Type::Path(type_path) = ty else {
        return None;
    };
    type_path.path.segments.last()
}

fn is_named_type(ty: &Type, name: &str) -> bool {
    type_segment(ty).is_some_and(|segment| segment.ident == name)
}

fn generic_type(ty: &Type) -> Option<&Type> {
    let PathArguments::AngleBracketed(args) = &type_segment(ty)?.arguments else {
        return None;
    };
    args.args.iter().find_map(|arg| match arg {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    })
}

fn is_temp_file(ty: &Type) -> bool {
    is_named_type(ty, "TempFile")
}

fn is_vec_temp_file(ty: &Type) -> bool {
    is_named_type(ty, "Vec") && generic_type(ty).is_some_and(is_temp_file)
}

fn expand(method: &str, args: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(args as MethodArgs);
    let func = parse_macro_input!(item as ItemFn);

    let method_ident = format_ident!("{}", method);
    let path = args.path;
    let fn_name = func.sig.ident.to_string();
    let register_fn = format_ident!("__rocket_openapi_register_{}", func.sig.ident);
    let mut options = args.options;

    // Classify handler arguments into the supported guards. Any other
    // argument shape is rejected with an explicit reason.
    let guards = match GuardSet::from_fn(&func) {
        Ok(guards) => guards,
        Err(error) => return error.to_compile_error().into(),
    };

    // `query = Model` overrides inference from a `Query<Model>` argument.
    let query_type: proc_macro2::TokenStream =
        if let Some(index) = options.iter().position(|(ident, _)| ident == "query") {
            let (_, expr) = options.remove(index);
            match expr {
                Expr::Path(path) => {
                    let path = path.path;
                    quote! { #path }
                }
                other => {
                    return syn::Error::new_spanned(other, "query must be a type path")
                        .to_compile_error()
                        .into()
                }
            }
        } else {
            guards
                .query
                .as_ref()
                .map(|ty| quote! { #ty })
                .unwrap_or_else(|| quote! { () })
        };

    let header_type = guards
        .header
        .as_ref()
        .map(|ty| quote! { #ty })
        .unwrap_or_else(|| quote! { () });
    let cookie_type = guards
        .cookie
        .as_ref()
        .map(|ty| quote! { #ty })
        .unwrap_or_else(|| quote! { () });
    let path_type = guards
        .path
        .as_ref()
        .map(|ty| quote! { #ty })
        .unwrap_or_else(|| quote! { () });
    let body_type = guards
        .body
        .as_ref()
        .map(|ty| quote! { #ty })
        .unwrap_or_else(|| quote! { () });

    // A form model carries a lifetime (`TempFile<'r>`). The registration
    // function has no lifetime context, so named lifetimes become `'_`.
    let form_collector = match guards.form.as_ref() {
        Some(ty) => {
            let mut doc_type = ty.clone();
            ReplaceLifetimes.visit_type_mut(&mut doc_type);
            quote! { ::rocket_openapi::WithForm::<#doc_type>::new() }
        }
        None => quote! { ::rocket_openapi::NoForm },
    };

    // `name` drives the derived operation id.
    let name = if let Some(index) = options.iter().position(|(ident, _)| ident == "name") {
        let (_, expr) = options.remove(index);
        match expr {
            Expr::Lit(syn::ExprLit {
                lit: Lit::Str(value), ..
            }) => value.value(),
            other => {
                return syn::Error::new_spanned(other, "name must be a string literal")
                    .to_compile_error()
                    .into()
            }
        }
    } else {
        fn_name
    };

    // Rocket requires dynamic segments to map to named guard parameters. The
    // method macros only accept model guards, so segments are
    // made anonymous and their original names are recorded for `Path<T>`.
    let raw_path = path.value();
    let segment_names = dynamic_segment_names(&raw_path);
    let path_segments = segment_names
        .iter()
        .map(|name| LitStr::new(name, path.span()))
        .collect::<Vec<_>>();
    let rocket_path = anonymize_dynamic_segments(&raw_path);
    let rocket_path = LitStr::new(&rocket_path, path.span());

    // `Form<T>` and `Body<T>` are FromData guards: Rocket needs `data = "<param>"`
    // so it knows which argument receives the request payload.
    let route_args = match guards.data_name.as_ref() {
        Some(name) => {
            let binding = LitStr::new(&format!("<{name}>"), name.span());
            quote! { #rocket_path, data = #binding }
        }
        None => quote! { #rocket_path },
    };

    // `doc_ui = false` skips documentation without dropping the Rocket route.
    if let Some(index) = options.iter().position(|(ident, _)| ident == "doc_ui") {
        let is_false = matches!(
            &options[index].1,
            Expr::Lit(syn::ExprLit {
                lit: Lit::Bool(value),
                ..
            }) if !value.value
        );
        options.remove(index);
        if is_false {
            return quote! {
                #[rocket::#method_ident(#route_args)]
                #func
            }
            .into();
        }
    }

    let mut fields = Vec::new();
    let mut tags: proc_macro2::TokenStream = quote! { ::core::iter::empty::<::rocket_openapi::Tag>() };
    let mut response_schemas: proc_macro2::TokenStream = quote! { ::std::collections::BTreeMap::new() };

    for (ident, expr) in options {
        if ident == "tags" {
            tags = quote! { #expr };
            continue;
        }
        if ident == "responses" {
            response_schemas = quote! {
                {
                    let definitions: ::rocket_openapi::ResponseDefinitions = (#expr).into();
                    ::rocket_openapi::set_responses(&mut operation, definitions)
                }
            };
            continue;
        }
        let field = format_ident!("{}", ident);
        fields.push(quote! {
            ::rocket_openapi::set_operation_field(&mut operation.#field, #expr);
        });
    }

    let expanded = quote! {
        #[rocket::#method_ident(#route_args)]
        #func

        fn #register_fn(api: &mut ::rocket_openapi::OpenAPI) {
            let mut operation = ::rocket_openapi::Operation::default();
            #(#fields)*
            let response_schemas = #response_schemas;
            api.register::<#header_type, #cookie_type, #path_type, #query_type, #body_type, _, _, _>(
                #method,
                #path,
                #name,
                operation,
                ::rocket_openapi::OperationCollectors::new(#form_collector, response_schemas),
                #tags,
            );
        }

        ::rocket_openapi::inventory::submit! {
            ::rocket_openapi::PathTemplate {
                method: #method,
                route: #rocket_path,
                segments: &[#(#path_segments),*],
            }
        }

        ::rocket_openapi::inventory::submit! {
            ::rocket_openapi::Registrar::new(#register_fn)
        }
    };

    expanded.into()
}

struct MethodArgs {
    path: LitStr,
    options: Vec<(Ident, Expr)>,
}

impl Parse for MethodArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let path: LitStr = input.parse()?;
        let mut options = Vec::new();

        if input.is_empty() {
            return Ok(Self { path, options });
        }
        input.parse::<Token![,]>()?;

        while !input.is_empty() {
            let ident: Ident = input.parse()?;
            input.parse::<Token![=]>()?;
            let expr: Expr = input.parse()?;
            options.push((ident, expr));

            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }

        Ok(Self { path, options })
    }
}

/// The four guard types a method handler may accept, each at most once.
#[derive(Default)]
struct GuardSet {
    header: Option<Type>,
    cookie: Option<Type>,
    path: Option<Type>,
    query: Option<Type>,
    form: Option<Type>,
    body: Option<Type>,
    request: bool,
    data_name: Option<Ident>,
}

impl GuardSet {
    fn from_fn(func: &ItemFn) -> syn::Result<Self> {
        let mut guards = Self::default();

        for input in &func.sig.inputs {
            let FnArg::Typed(PatType { ty, pat, .. }) = input else {
                return Err(syn::Error::new_spanned(
                    input,
                    "method handlers only accept `Header<T>`, `Cookie<T>`, `Path<T>`, `Query<T>`, \
                     `Form<T>`, `Body<T>` and `&Request`; `self` and receiver arguments are not allowed",
                ));
            };

            let Some((guard, model)) = guard_type(ty) else {
                return Err(syn::Error::new_spanned(
                    ty,
                    "unsupported handler argument; only `Header<T>`, `Cookie<T>`, `Path<T>`, `Query<T>`, \
                     `Form<T>`, `Body<T>` and `&Request` are allowed",
                ));
            };

            if guard == GuardKind::Request {
                if guards.request {
                    return Err(syn::Error::new_spanned(
                        pat,
                        "duplicate `Request` guard; a handler may take at most one `&Request`",
                    ));
                }
                guards.request = true;
                continue;
            }

            let slot = match guard {
                GuardKind::Header => &mut guards.header,
                GuardKind::Cookie => &mut guards.cookie,
                GuardKind::Path => &mut guards.path,
                GuardKind::Query => &mut guards.query,
                GuardKind::Form => &mut guards.form,
                GuardKind::Body => &mut guards.body,
                GuardKind::Request => unreachable!(),
            };
            if slot.is_some() {
                return Err(syn::Error::new_spanned(
                    pat,
                    format!(
                        "duplicate `{guard}` guard; each of Header/Cookie/Path/Query/Form/Body \
                             may appear at most once"
                    ),
                ));
            }
            if guard.is_data() {
                if guards.data_name.is_some() {
                    return Err(syn::Error::new_spanned(
                        pat,
                        "only one data guard is allowed; `Form<T>` and `Body<T>` cannot be used together",
                    ));
                }
                let Pat::Ident(ident) = &**pat else {
                    return Err(syn::Error::new_spanned(
                        pat,
                        format!("the `{guard}` guard must use a plain identifier binding"),
                    ));
                };
                guards.data_name = Some(ident.ident.clone());
            }
            *slot = Some(model.clone());
        }

        Ok(guards)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GuardKind {
    Header,
    Cookie,
    Path,
    Query,
    Form,
    Body,
    Request,
}

impl GuardKind {
    /// `Form<T>` and `Body<T>` read the request body via Rocket's data guard.
    fn is_data(self) -> bool {
        matches!(self, Self::Form | Self::Body)
    }
}

impl std::fmt::Display for GuardKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Header => "Header",
            Self::Cookie => "Cookie",
            Self::Path => "Path",
            Self::Query => "Query",
            Self::Form => "Form",
            Self::Body => "Body",
            Self::Request => "Request",
        };
        write!(f, "{name}")
    }
}

/// Match a handler argument against the supported guards and return its kind
/// and model type. `&Request` is accepted as a plain Rocket request guard.
fn guard_type(ty: &Type) -> Option<(GuardKind, Type)> {
    if let Type::Reference(reference) = ty {
        if is_request_path(&reference.elem) {
            return Some((GuardKind::Request, (*reference.elem).clone()));
        }
    }

    let Type::Path(type_path) = ty else {
        return None;
    };
    let segment = type_path.path.segments.last()?;
    let kind = match segment.ident.to_string().as_str() {
        "Header" => GuardKind::Header,
        "Cookie" => GuardKind::Cookie,
        "Path" => GuardKind::Path,
        "Query" => GuardKind::Query,
        "Form" => GuardKind::Form,
        "Body" => GuardKind::Body,
        "Request" => return Some((GuardKind::Request, ty.clone())),
        _ => return None,
    };
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    for arg in &args.args {
        if let syn::GenericArgument::Type(model) = arg {
            return Some((kind, model.clone()));
        }
    }
    None
}

fn is_request_path(ty: &Type) -> bool {
    let Type::Path(type_path) = ty else {
        return false;
    };
    type_path
        .path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Request")
}

/// Replace every named lifetime in a type with `'_`, for use inside the
/// registration function which has no lifetime parameters in scope.
struct ReplaceLifetimes;

impl VisitMut for ReplaceLifetimes {
    fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
        *lifetime = Lifetime::new("'_", lifetime.apostrophe);
    }
}

/// Collect the original names of every dynamic segment in declaration order.
///
/// For a trailing segment such as `<rest..>` the `..` suffix is stripped,
/// matching Rocket's syntax for a catch-all segment.
fn dynamic_segment_names(path: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('<') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            break;
        };
        names.push(after[..end].trim_end_matches("..").to_string());
        rest = &after[end + 1..];
    }
    names
}

/// Replace each `<name>` dynamic segment with an anonymous `<_>` placeholder.
fn anonymize_dynamic_segments(path: &str) -> String {
    let mut result = String::with_capacity(path.len());
    let bytes = path.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'<' {
            if let Some(end) = path[index..].find('>') {
                result.push_str("<_>");
                index += end + 1;
                continue;
            }
        }
        let ch = path[index..].chars().next().expect("incomplete UTF-8 in path");
        result.push(ch);
        index += ch.len_utf8();
    }

    result
}
