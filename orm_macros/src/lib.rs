mod codegen;
mod column;
mod rules;
mod table;

use proc_macro::TokenStream;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Model, attributes(table_name, pk, unique, autoincrement))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input).unwrap_or_else(|e| e.to_compile_error()).into()
}

fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let table = table::table_name(input)?;
    let columns = column::map_columns(input)?;
    rules::validate(&columns)?;
    Ok(codegen::impl_model(&input.ident, &table, &columns))
}