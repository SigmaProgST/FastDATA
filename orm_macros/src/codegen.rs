use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;
use crate::{column::{ColumnSpec, Kind}, typed};

/// Generates the `::orm_core::Model` trait implementation token stream for a struct.
/// - `ident`: Identifier of the struct implementing `Model`.
/// - `table`: Database table name assigned to the generated schema.
/// - `columns`: Slice of parsed column specifications for the table.
/// - Returns: `TokenStream` (generated `impl ::orm_core::Model for #ident { ... }` block).
/// - Panics/Errors: None.
///
/// ```ignore
/// # use proc_macro2::Span;
/// # use syn::Ident;
/// # use crate::impl_model;
/// let ident = Ident::new("User", Span::call_site());
/// let _tokens = impl_model(&ident, "users", &[]);
/// ```
pub fn impl_model(ident: &Ident, table: &str, columns: &[ColumnSpec]) -> TokenStream {
    let typed = typed::methods(columns);
    let columns = columns.iter().map(column_tokens);
    quote! {
        impl ::orm_core::Model for #ident {
            fn schema() -> ::orm_core::Table {
                ::orm_core::Table { name: #table.to_string(), columns: vec![#(#columns),*] }
            }

            #typed
        }
    }
}

/// Converts a `ColumnSpec` into the token stream constructing an `::orm_core::Column`.
/// - `c`: Parsed column specification to translate into tokens.
/// - Returns: `TokenStream` (struct literal expression for `::orm_core::Column`).
/// - Panics/Errors: None.
fn column_tokens(c: &ColumnSpec) -> TokenStream {
    let ColumnSpec { name, is_pk, is_nullable, is_unique, autoincrement, .. } = c;
    let kind = match c.kind {
        Kind::Int => quote!(Int),
        Kind::Text => quote!(Text),
        Kind::Bool => quote!(Bool),
        Kind::Float => quote!(Float),
        Kind::Blob => quote!(Blob),
        Kind::Any => quote!(Any),
    };
    quote! {
        ::orm_core::Column {
            name: #name.to_string(),
            col_type: ::orm_core::ColumnType::#kind,
            is_pk: #is_pk,
            is_nullable: #is_nullable,
            is_unique: #is_unique,
            autoincrement: #autoincrement,
        }
    }
}
