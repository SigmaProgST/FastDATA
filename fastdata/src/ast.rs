use serde::{Deserialize, Serialize};

/// Supported logical column types for FastDATA table schemas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnType {
    Int,
    Text,
    Bool,
    Float,
    Blob,
    /// Dynamic untyped column mapped to `Value`.
    Any,
}

/// Schema definition and constraints for a single table column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub col_type: ColumnType,
    /// Only one primary key is allowed per table, and it cannot be nullable.
    pub is_pk: bool,
    pub is_nullable: bool,
    pub is_unique: bool,
    /// Valid only when `is_pk` is `true` and `col_type` is `ColumnType::Int`.
    pub autoincrement: bool,
}

/// Schema definition of a database table and its ordered columns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
}
