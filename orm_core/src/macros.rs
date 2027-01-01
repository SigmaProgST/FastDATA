//! Helper macros.

/// Builds column/value pairs with keyword-like syntax.
/// - `$name = $value`: Column name and any value convertible into `Value`.
/// - Returns: `&[(&str, Value)]`.
/// - Panics/Errors: None.
///
/// ```
/// let values = orm_core::fields!(name = "Ana", age = 30);
/// assert_eq!(values.len(), 2);
/// ```
#[macro_export]
macro_rules! fields {
    ($($name:ident = $value:expr),+ $(,)?) => {
        &[$((stringify!($name), $crate::Value::from($value))),+]
    };
}
