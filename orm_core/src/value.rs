//! Values sent to and retrieved from the database.

/// Represents a dynamically typed value transferred between Rust and the database.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Int(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

macro_rules! from {
    ($($t:ty => $variant:ident),*) => {$(
        impl From<$t> for Value {
            fn from(v: $t) -> Self { Self::$variant(v.into()) }
        }
    )*};
}
from!(i8 => Int, i16 => Int, i32 => Int, i64 => Int, u8 => Int, u16 => Int, u32 => Int,
      bool => Int, f32 => Real, f64 => Real, String => Text, &str => Text, Vec<u8> => Blob);

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self { v.map_or(Self::Null, Into::into) }
}

/// One row, ordered like the table columns.
pub type Row = Vec<Value>;
