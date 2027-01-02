mod codegen;
mod column;
mod rules;
mod table;
mod typed;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

/// Derives the `::fastdata::Model` implementation for a struct using its table and column attributes.
/// - `input`: Raw token stream of the annotated struct definition.
/// - Returns: `TokenStream` (generated `impl ::fastdata::Model` block, or a `compile_error!` on validation failure).
/// - Panics/Errors: Emits compile-time errors if parsing, attribute resolution, column mapping, or rule validation fails.
///
/// ```ignore
/// # use fastdata_macros::Model;
/// #[derive(Model)]
/// #[table_name = "users"]
/// struct User {
///     #[pk]
///     id: i64,
/// }
/// ```
#[proc_macro_derive(Model, attributes(table_name, pk, unique, autoincrement))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

/// Validates a parsed `DeriveInput` and generates the `Model` implementation token stream.
/// - `input`: Parsed syntax tree of the target struct.
/// - Returns: `syn::Result<proc_macro2::TokenStream>` (generated `impl` tokens on success).
/// - Panics/Errors: Returns `Err` if resolving the table name, mapping columns, or validating rules fails.
fn expand(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let table = table::table_name(input)?;
    let columns = column::map_columns(input)?;
    rules::validate(&columns)?;
    Ok(codegen::impl_model(&input.ident, &table, &columns))
}
