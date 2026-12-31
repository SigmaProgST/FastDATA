use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;
use crate::column::{ColumnSpec, Kind};

pub fn impl_model(ident: &Ident, table: &str, columns: &[ColumnSpec]) -> TokenStream {
    let columns = columns.iter().map(column_tokens);
    quote! {
        impl ::orm_core::Model for #ident {
            fn schema() -> ::orm_core::Table {
                ::orm_core::Table { name: #table.to_string(), columns: vec![#(#columns),*] }
            }
        }
    }
}

fn column_tokens(c: &ColumnSpec) -> TokenStream {
    let ColumnSpec { name, is_pk, is_nullable, is_unique, autoincrement, .. } = c;
    let kind = match c.kind {
        Kind::Int => quote!(Int),
        Kind::Text => quote!(Text),
        Kind::Bool => quote!(Bool),
        Kind::Float => quote!(Float),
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
