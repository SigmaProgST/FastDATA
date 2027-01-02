//! SQLite dialect (3.37+, `STRICT` tables).
pub mod db;
pub mod ddl;
pub mod dml;
pub mod dql;
pub mod filter;
pub(crate) mod flush;
pub mod migrate;
mod plan;
pub(crate) mod pool;
pub mod query;
mod value;

pub use filter::Filter;
pub use plan::{backfill_value, plan};

/// Wraps a SQLite identifier in double quotes with internal quotes escaped.
/// - `ident`: Raw table or column identifier to quote.
/// - Returns: `String` (double-quoted identifier, e.g. `"my""col"`).
/// - Panics/Errors: None.
pub(crate) fn quote(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

/// Represents a SQL statement alongside its bound parameters so values are never interpolated into SQL text.
#[derive(Debug, PartialEq)]
pub struct Statement {
    pub sql: String,
    pub params: Vec<crate::Value>,
}

/// Validates that a column name exists in `table` and returns its quoted identifier.
/// - `table`: Model table schema to check against.
/// - `name`: Column name to validate and quote.
/// - Returns: `crate::Result<String>` (quoted column identifier if declared in `table`).
/// - Panics/Errors: Returns `Err` if `name` is not declared in `table.columns`.
pub(crate) fn column(table: &crate::Table, name: &str) -> crate::Result<String> {
    if table.columns.iter().any(|c| c.name == name) {
        Ok(quote(name))
    } else {
        Err(format!("la columna '{name}' no existe en '{}'", table.name).into())
    }
}
