//! Helper macros.

/// Optional shorthand for building column/value pairs with keyword-like syntax.
/// CRUD methods also accept tuples, arrays, vectors and maps directly, so this
/// macro is not required for inserts or updates.
/// - `$name = $value`: Column name and any value convertible into `Value`.
/// - Returns: `&[(&str, Value)]`.
/// - Panics/Errors: None.
///
/// ```
/// let values = fastdata::fields!(name = "Ana", age = 30);
/// assert_eq!(values.len(), 2);
/// ```
#[macro_export]
macro_rules! fields {
    ($($name:ident = $value:expr),+ $(,)?) => {
        &[$((stringify!($name), $crate::Value::from($value))),+]
    };
}
