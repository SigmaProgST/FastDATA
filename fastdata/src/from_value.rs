//! Typed decoding of `Value` into Rust field types.
use crate::{Result, Row, Value};

/// Conversion from a stored `Value` into a typed Rust field.
pub trait FromValue: Sized {
    /// Converts a single stored database value into `Self`.
    /// - `value`: Value read from the database.
    /// - Returns: `Result<Self>` (the converted field value on success).
    /// - Panics/Errors: Returns `Err` if the variant type or integer range does not match `Self`.
    ///
    /// ```
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{FromValue, Value};
    /// assert_eq!(i32::from_value(Value::Int(7))?, 7);
    /// # Ok(())
    /// # }
    /// ```
    fn from_value(value: Value) -> Result<Self>;
}

macro_rules! from_int {
    ($($t:ty),*) => {$(
        impl FromValue for $t {
            fn from_value(value: Value) -> Result<Self> {
                match value {
                    Value::Int(v) => Ok(<$t>::try_from(v)?),
                    other => Err(mismatch(stringify!($t), &other)),
                }
            }
        }
    )*};
}
from_int!(i8, i16, i32, i64, u8, u16, u32);
impl FromValue for u64 {
    fn from_value(value: Value) -> Result<Self> {
        match value {
            Value::Int(v) => Ok(u64::try_from(v)?),
            Value::UInt(v) => Ok(v),
            other => Err(mismatch("u64", &other)),
        }
    }
}
impl FromValue for usize {
    fn from_value(value: Value) -> Result<Self> {
        match value {
            Value::Int(v) => Ok(usize::try_from(v)?),
            Value::UInt(v) => Ok(usize::try_from(v)?),
            other => Err(mismatch("usize", &other)),
        }
    }
}

macro_rules! from_variant {
    ($($t:ty => $pattern:pat => $out:expr),*) => {$(
        impl FromValue for $t {
            fn from_value(value: Value) -> Result<Self> {
                match value {
                    $pattern => Ok($out),
                    other => Err(mismatch(stringify!($t), &other)),
                }
            }
        }
    )*};
}
from_variant!(
    f64 => Value::Real(v) => v,
    f32 => Value::Real(v) => v as f32,
    bool => Value::Int(v @ (0 | 1)) => v == 1,
    String => Value::Text(v) => v,
    Vec<u8> => Value::Blob(v) => v
);

impl FromValue for Value {
    fn from_value(value: Value) -> Result<Self> {
        Ok(value)
    }
}

impl<T: FromValue> FromValue for Option<T> {
    fn from_value(value: Value) -> Result<Self> {
        match value {
            Value::Null => Ok(None),
            other => T::from_value(other).map(Some),
        }
    }
}

/// Builds a type-mismatch error message for an unexpected stored value.
/// - `expected`: Name of the target Rust type.
/// - `found`: Value actually read from the database.
/// - Returns: `Box<dyn std::error::Error>` (boxed error describing the expected type and actual value).
/// - Panics/Errors: None.
fn mismatch(expected: &str, found: &Value) -> Box<dyn std::error::Error> {
    format!("se esperaba {expected} y se encontró {found:?}").into()
}

/// Sequential iterator-backed reader used by the derived `from_row` implementation.
pub struct RowReader(std::vec::IntoIter<Value>);

impl RowReader {
    /// Creates a row reader after verifying that the row length matches the expected column count.
    /// - `row`: Ordered list of column values to decode.
    /// - `width`: Expected number of columns in the row.
    /// - Returns: `Result<Self>` (a `RowReader` ready to consume values sequentially).
    /// - Panics/Errors: Returns `Err` if `row.len()` does not equal `width`.
    ///
    /// ```
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::RowReader;
    /// assert!(RowReader::new(vec![], 1).is_err());
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(row: Row, width: usize) -> Result<Self> {
        if row.len() != width {
            return Err(format!(
                "la fila tiene {} columnas y se esperaban {width}",
                row.len()
            )
            .into());
        }
        Ok(Self(row.into_iter()))
    }

    /// Consumes and decodes the next column value in the row.
    /// - `column`: Column name included in error messages if decoding fails.
    /// - Returns: `Result<T>` (the decoded value converted via `FromValue`).
    /// - Panics/Errors: Returns `Err` if no values remain or if `T::from_value` fails.
    ///
    /// ```
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{RowReader, Value};
    /// let mut row = RowReader::new(vec![Value::Int(1)], 1)?;
    /// assert_eq!(row.next::<i64>("id")?, 1);
    /// # Ok(())
    /// # }
    /// ```
    pub fn next<T: FromValue>(&mut self, column: &str) -> Result<T> {
        let value = self
            .0
            .next()
            .ok_or_else(|| format!("falta la columna '{column}'"))?;
        T::from_value(value).map_err(|e| format!("columna '{column}': {e}").into())
    }
}
