use syn::{DeriveInput, Expr, ExprLit, Lit};

/// Resolves the SQL table name from `#[table_name = "..."]` or defaults to the lowercase struct name.
/// - `input`: Parsed `DeriveInput` syntax tree of the target struct.
/// - Returns: `syn::Result<String>` (explicit attribute string or lowercased `input.ident`).
/// - Panics/Errors: Returns `Err` if `#[table_name]` is not a name-value attribute or its value is not a string literal.
///
/// ```ignore
/// # use syn::parse_quote;
/// # use crate::table::table_name;
/// let input: syn::DeriveInput = parse_quote! {
///     struct User { id: i64 }
/// };
/// assert_eq!(table_name(&input).unwrap(), "user");
/// ```
pub fn table_name(input: &DeriveInput) -> syn::Result<String> {
    for attr in &input.attrs {
        if attr.path().is_ident("table_name") {
            return match &attr.meta.require_name_value()?.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) => Ok(s.value()),
                other => Err(syn::Error::new_spanned(other, "se esperaba un texto")),
            };
        }
    }
    Ok(input.ident.to_string().to_lowercase())
}
