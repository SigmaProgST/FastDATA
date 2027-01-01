//! Conversions between `Value` and SQLite.
use rusqlite::types::{ToSql, ToSqlOutput, ValueRef};
use crate::Value;

impl ToSql for Value {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Borrowed(match self {
            Self::Null => ValueRef::Null,
            Self::Int(v) => ValueRef::Integer(*v),
            Self::Real(v) => ValueRef::Real(*v),
            Self::Text(v) => ValueRef::Text(v.as_bytes()),
            Self::Blob(v) => ValueRef::Blob(v),
        }))
    }
}

impl Value {
    /// Converts a borrowed `rusqlite::types::ValueRef` into an owned `Value`.
    /// - `v`: Borrowed SQLite value reference read from a query row.
    /// - Returns: `crate::Result<Self>` (owned `Value` matching the SQLite storage class).
    /// - Panics/Errors: Returns `Err` if a `ValueRef::Text` payload is not valid UTF-8.
    pub(crate) fn read(v: ValueRef<'_>) -> crate::Result<Self> {
        Ok(match v {
            ValueRef::Null => Self::Null,
            ValueRef::Integer(v) => Self::Int(v),
            ValueRef::Real(v) => Self::Real(v),
            ValueRef::Text(v) => Self::Text(std::str::from_utf8(v)?.to_owned()),
            ValueRef::Blob(v) => Self::Blob(v.to_vec()),
        })
    }
}
