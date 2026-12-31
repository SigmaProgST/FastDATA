use proc_macro2::Span;
use syn::{spanned::Spanned, Data, DeriveInput, Field, Fields, GenericArgument, PathArguments, Type};

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Int, Text, Bool, Float }

pub struct ColumnSpec {
    pub name: String,
    pub kind: Kind,
    pub is_pk: bool,
    pub is_nullable: bool,
    pub is_unique: bool,
    pub autoincrement: bool,
    pub span: Span,
}

pub fn map_columns(input: &DeriveInput) -> syn::Result<Vec<ColumnSpec>> {
    let error = || syn::Error::new_spanned(&input.ident, "Model requiere un struct con campos con nombre");
    let Data::Struct(data) = &input.data else { return Err(error()) };
    let Fields::Named(fields) = &data.fields else { return Err(error()) };
    fields.named.iter().map(map_column).collect()
}

fn map_column(field: &Field) -> syn::Result<ColumnSpec> {
    let has = |a: &str| field.attrs.iter().any(|x| x.path().is_ident(a));
    let (inner, is_nullable) = match option_inner(&field.ty) {
        Some(t) => (t, true),
        None => (&field.ty, false),
    };
    Ok(ColumnSpec {
        name: field.ident.as_ref().unwrap().to_string(),
        kind: map_type(inner)?,
        is_pk: has("pk"),
        is_nullable,
        is_unique: has("unique"),
        autoincrement: has("autoincrement"),
        span: field.span(),
    })
}

fn map_type(ty: &Type) -> syn::Result<Kind> {
    if let Type::Path(p) = ty {
        if let Some(ident) = p.path.get_ident() {
            match ident.to_string().as_str() {
                "i32" | "i64" => return Ok(Kind::Int),
                "String" => return Ok(Kind::Text),
                "bool" => return Ok(Kind::Bool),
                "f32" | "f64" => return Ok(Kind::Float),
                _ => {}
            }
        }
    }
    Err(syn::Error::new_spanned(ty, "tipo no soportado"))
}

fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    let seg = p.path.segments.last()?;
    if seg.ident != "Option" { return None; }
    let PathArguments::AngleBracketed(args) = &seg.arguments else { return None };
    match args.args.first()? {
        GenericArgument::Type(t) => Some(t),
        _ => None,
    }
}
