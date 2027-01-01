//! Helper macros.

/// Builds the column/value list for `insert` and `update`.
///
/// ```
/// let values = fastdata::set! { "nombre" => "Juan", "edad" => 25 };
/// assert_eq!(values.len(), 2);
/// ```
#[macro_export]
macro_rules! set {
    ($($column:expr => $value:expr),+ $(,)?) => {
        ::std::vec![$(($column, $crate::Value::from($value))),+]
    };
}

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
