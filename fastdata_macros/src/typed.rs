//! Generates the typed conversion methods of `Model`.
use crate::column::ColumnSpec;
use proc_macro2::TokenStream;
use quote::quote;

/// Builds `to_values` and `from_row` for the parsed columns.
/// - `columns`: Column specifications in field order.
/// - Returns: Token stream with both methods.
/// - Panics/Errors: None.
pub(crate) fn methods(columns: &[ColumnSpec]) -> TokenStream {
    let pushes = columns.iter().map(push_value);
    let reads = columns.iter().map(|c| {
        let (ident, name) = (&c.ident, &c.name);
        quote!(#ident: row.next(#name)?)
    });
    let width = columns.len();
    quote! {
        fn to_values(&self) -> ::std::vec::Vec<(&'static str, ::fastdata::Value)> {
            let mut values = ::std::vec::Vec::new();
            #(#pushes)*
            values
        }

        fn from_row(row: ::fastdata::Row) -> ::fastdata::Result<Self> {
            #[allow(unused_mut, unused_variables)]
            let mut row = ::fastdata::RowReader::new(row, #width)?;
            ::std::result::Result::Ok(Self { #(#reads),* })
        }
    }
}

/// Builds the statement that adds one field to `values`.
/// - `c`: Column specification.
/// - Returns: Token stream; an unset autoincrement key (`0`) is skipped.
/// - Panics/Errors: None.
fn push_value(c: &ColumnSpec) -> TokenStream {
    let (ident, name) = (&c.ident, &c.name);
    let push = quote! {
        values.push((#name, ::fastdata::Value::from(::std::clone::Clone::clone(&self.#ident))));
    };
    if c.autoincrement {
        quote!(if self.#ident != 0 { #push })
    } else {
        push
    }
}
