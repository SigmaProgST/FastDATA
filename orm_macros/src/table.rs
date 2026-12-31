use syn::{DeriveInput, Expr, ExprLit, Lit};

/// `#[table_name = "..."]` o el nombre del struct en minúsculas.
pub fn table_name(input: &DeriveInput) -> syn::Result<String> {
    for attr in &input.attrs {
        if attr.path().is_ident("table_name") {
            return match &attr.meta.require_name_value()?.value {
                Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) => Ok(s.value()),
                other => Err(syn::Error::new_spanned(other, "se esperaba un texto")),
            };
        }
    }
    Ok(input.ident.to_string().to_lowercase())
}
