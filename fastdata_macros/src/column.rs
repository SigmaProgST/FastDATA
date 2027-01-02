use proc_macro2::Span;
use syn::{
    Data, DeriveInput, Field, Fields, GenericArgument, PathArguments, Type, spanned::Spanned,
};

/// Supported column data kinds mapped from Rust field types.
#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Int,
    Text,
    Bool,
    Float,
    Blob,
    Any,
}

/// Parsed schema specification for a single struct field mapped to a database column.
pub struct ColumnSpec {
    pub ident: syn::Ident,
    pub name: String,
    pub kind: Kind,
    pub is_pk: bool,
    pub is_nullable: bool,
    pub is_unique: bool,
    pub autoincrement: bool,
    pub span: Span,
}

/// Extracts column specifications from the named fields of a derived struct.
/// - `input`: Parsed `DeriveInput` syntax tree of the target item.
/// - Returns: `syn::Result<Vec<ColumnSpec>>` (ordered column specs for each named field).
/// - Panics/Errors: Returns `Err` if `input` is not a struct with named fields or if any field has an unsupported type.
///
/// ```ignore
/// # use syn::parse_quote;
/// # use crate::map_columns;
/// let input: syn::DeriveInput = parse_quote! {
///     struct User { #[pk] id: i64 }
/// };
/// assert_eq!(map_columns(&input).unwrap().len(), 1);
/// ```
pub fn map_columns(input: &DeriveInput) -> syn::Result<Vec<ColumnSpec>> {
    let error = || {
        syn::Error::new_spanned(
            &input.ident,
            "Model requiere un struct con campos con nombre",
        )
    };
    let Data::Struct(data) = &input.data else {
        return Err(error());
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(error());
    };
    fields.named.iter().map(map_column).collect()
}

/// Converts a single named struct field and its attributes into a `ColumnSpec`.
/// - `field`: Parsed struct field to inspect.
/// - Returns: `syn::Result<ColumnSpec>` (column metadata with nullability inferred from `Option<T>`).
/// - Panics/Errors: Returns `Err` if the inner field type is unsupported; panics if `field.ident` is `None`.
fn map_column(field: &Field) -> syn::Result<ColumnSpec> {
    let has = |a: &str| field.attrs.iter().any(|x| x.path().is_ident(a));
    let (inner, is_nullable) = match option_inner(&field.ty) {
        Some(t) => (t, true),
        None => (&field.ty, false),
    };
    Ok(ColumnSpec {
        ident: field.ident.clone().unwrap(),
        // `r#type` is stored as the column `type`.
        name: syn::ext::IdentExt::unraw(field.ident.as_ref().unwrap()).to_string(),
        kind: map_type(inner)?,
        is_pk: has("pk"),
        is_nullable,
        is_unique: has("unique"),
        autoincrement: has("autoincrement"),
        span: field.span(),
    })
}

/// Maps a Rust `Type` AST node to its corresponding database column `Kind`.
/// - `ty`: Inner Rust type (with any outer `Option<...>` already unwrapped).
/// - Returns: `syn::Result<Kind>` (matching `Kind` variant, e.g., `i64` -> `Kind::Int`, `Vec<u8>` -> `Kind::Blob`).
/// - Panics/Errors: Returns `Err` if `ty` is not one of the supported primitive, `String`, `Vec<u8>`, or `Value` types.
fn map_type(ty: &Type) -> syn::Result<Kind> {
    // Vec<u8> es genérico: get_ident no lo reconoce
    if quote::quote!(#ty).to_string() == "Vec < u8 >" {
        return Ok(Kind::Blob);
    }
    let ident = match ty {
        Type::Path(p) => p.path.get_ident().map(ToString::to_string),
        _ => None,
    };
    match ident.as_deref() {
        Some("i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "usize") => {
            return Ok(Kind::Int);
        }
        Some("String") => return Ok(Kind::Text),
        Some("bool") => return Ok(Kind::Bool),
        Some("f32" | "f64") => return Ok(Kind::Float),
        Some("Value") => return Ok(Kind::Any),
        _ => {}
    }
    Err(syn::Error::new_spanned(ty, "tipo no soportado"))
}

/// Unwraps the inner type `T` if `ty` is an `Option<T>`.
/// - `ty`: Field type to inspect.
/// - Returns: `Option<&Type>` (`Some(&T)` for `Option<T>`, or `None` otherwise).
/// - Panics/Errors: None.
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    let seg = p.path.segments.last()?;
    if seg.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &seg.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(t) => Some(t),
        _ => None,
    }
}
