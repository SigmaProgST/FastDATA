use crate::{
    column::{ColumnSpec, Kind},
    typed,
};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

/// Generates the `::fastdata::Model` trait implementation token stream for a struct.
/// - `ident`: Identifier of the struct implementing `Model`.
/// - `table`: Database table name assigned to the generated schema.
/// - `columns`: Slice of parsed column specifications for the table.
/// - Returns: `TokenStream` (generated `impl ::fastdata::Model for #ident { ... }` block).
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
    let shortcuts = field_shortcuts(columns);
    let columns = columns.iter().map(column_tokens);
    quote! {
        impl ::fastdata::Model for #ident {
            fn schema() -> ::fastdata::Table {
                ::fastdata::Table { name: #table.to_string(), columns: vec![#(#columns),*] }
            }

            #typed
        }
        // Not every model uses every generated method; `__` and `AND` are intentional.
        #[allow(dead_code, non_snake_case)]
        impl #ident {
            /// Every row.
            pub fn all() -> ::fastdata::Result<::std::vec::Vec<Self>> { ::fastdata::Query::<Self>::new(::fastdata::Q::All).all() }
            /// Inserts an instance and returns it as stored, with its generated key.
            pub fn create(item: Self) -> ::fastdata::Result<Self> {
                let values = <Self as ::fastdata::Model>::to_values(&item);
                ::fastdata::__insert_returning::<Self>(values)
            }
            /// Inserts column/value pairs and returns the stored row.
            pub fn insert<'a>(values: impl ::fastdata::IntoValues<'a>) -> ::fastdata::Result<Self> {
                ::fastdata::__insert_returning::<Self>(values)
            }
            pub fn order_by_asc(column: &str) -> ::fastdata::Query<Self> { ::fastdata::Query::<Self>::new(::fastdata::Q::All).order_by_asc(column) }
            pub fn order_by_desc(column: &str) -> ::fastdata::Query<Self> { ::fastdata::Query::<Self>::new(::fastdata::Q::All).order_by_desc(column) }
            pub fn limit(n: usize) -> ::fastdata::Query<Self> { ::fastdata::Query::<Self>::new(::fastdata::Q::All).limit(n) }
            /// Advanced: query from `Q` expressions.
            pub fn query(filters: impl ::fastdata::IntoFilters) -> ::fastdata::Query<Self> { ::fastdata::Query::new(filters) }
            /// Advanced: delete from `Q` expressions.
            pub fn delete(filters: impl ::fastdata::IntoFilters) -> ::fastdata::Result<usize> { ::fastdata::Query::<Self>::new(filters).delete() }
            #shortcuts
        }
    }
}

/// Converts a `ColumnSpec` into the token stream constructing an `::fastdata::Column`.
/// - `c`: Parsed column specification to translate into tokens.
/// - Returns: `TokenStream` (struct literal expression for `::fastdata::Column`).
/// - Panics/Errors: None.
fn column_tokens(c: &ColumnSpec) -> TokenStream {
    let ColumnSpec {
        name,
        is_pk,
        is_nullable,
        is_unique,
        autoincrement,
        ..
    } = c;
    let kind = match c.kind {
        Kind::Int => quote!(Int),
        Kind::Text => quote!(Text),
        Kind::Bool => quote!(Bool),
        Kind::Float => quote!(Float),
        Kind::Blob => quote!(Blob),
        Kind::Any => quote!(Any),
    };
    quote! {
        ::fastdata::Column {
            name: #name.to_string(),
            col_type: ::fastdata::ColumnType::#kind,
            is_pk: #is_pk,
            is_nullable: #is_nullable,
            is_unique: #is_unique,
            autoincrement: #autoincrement,
        }
    }
}

/// Builds `field(value)` and `field__lookup(..)` constructors for every column.
fn field_shortcuts(columns: &[ColumnSpec]) -> TokenStream {
    let value = quote!(impl ::std::convert::Into<::fastdata::Value>);
    let query = quote!(::fastdata::Query<Self>);
    let methods = columns.iter().map(|c| {
        let (field, col) = (&c.ident, &c.name);
        let lookup = |op: &str| format_ident!("{}__{}", col, op);
        let compare = ["eq", "ne", "gt", "gte", "lt", "lte", "like", "contains"].iter().map(|op| {
            let (name, q) = (lookup(op), format_ident!("{}", op));
            quote!(pub fn #name(value: #value) -> #query { ::fastdata::Query::new(::fastdata::Q::#q(#col, value)) })
        });
        let (between, is_null, is_not_null, is_in, not_in) =
            (lookup("between"), lookup("is_null"), lookup("is_not_null"), lookup("is_in"), lookup("not_in"));
        quote! {
            /// Rows where this column equals `value`.
            pub fn #field(value: #value) -> #query { ::fastdata::Query::new(::fastdata::Q::eq(#col, value)) }
            #(#compare)*
            pub fn #between(min: #value, max: #value) -> #query { ::fastdata::Query::new(::fastdata::Q::between(#col, min, max)) }
            pub fn #is_null() -> #query { ::fastdata::Query::new(::fastdata::Q::is_null(#col)) }
            pub fn #is_not_null() -> #query { ::fastdata::Query::new(::fastdata::Q::is_not_null(#col)) }
            pub fn #is_in<I, V>(values: I) -> #query where I: ::std::iter::IntoIterator<Item = V>, V: ::std::convert::Into<::fastdata::Value> {
                ::fastdata::Query::new(::fastdata::Q::is_in(#col, values))
            }
            pub fn #not_in<I, V>(values: I) -> #query where I: ::std::iter::IntoIterator<Item = V>, V: ::std::convert::Into<::fastdata::Value> {
                ::fastdata::Query::new(::fastdata::Q::not_in(#col, values))
            }
        }
    });
    quote!(#(#methods)*)
}
