//! SELECT statement builder.
use super::{quote, Filter, Statement};
use crate::{Result, Table};

/// Builds a parameterized `SELECT` statement for all columns declared in `table` matching `filter`.
/// - `table`: Target table schema whose columns are selected and used to validate `filter`.
/// - `filter`: Condition rendered into the `WHERE` clause.
/// - Returns: `Result<Statement>` (SQL text with quoted column/table names and bound parameters).
/// - Panics/Errors: Returns `Err` if rendering `filter` fails (e.g., unknown column).
///
/// ```ignore
/// # use crate::{Table, sqlite::{Filter, dql::select}};
/// # fn example(table: &Table, filter: &Filter) {
/// let _stmt = select(table, filter);
/// # }
/// ```
pub fn select(table: &Table, filter: &Filter) -> Result<Statement> {
    let cols = table.columns.iter().map(|c| quote(&c.name)).collect::<Vec<_>>().join(", ");
    let mut params = Vec::new();
    let condition = filter.render(table, &mut params)?;
    Ok(Statement {
        sql: format!("SELECT {cols} FROM {} WHERE {condition}", quote(&table.name)),
        params,
    })
}

/// Builds a `SELECT` of the row SQLite just inserted.
pub(crate) fn select_rowid(table: &Table, rowid: i64) -> Statement {
    let cols = table.columns.iter().map(|c| quote(&c.name)).collect::<Vec<_>>().join(", ");
    Statement {
        sql: format!("SELECT {cols} FROM {} WHERE _rowid_ = ?", quote(&table.name)),
        params: vec![crate::Value::Int(rowid)],
    }
}

/// Builds a `SELECT` limited to the first row by primary key.
/// - `table`: Target schema; `filter`: `WHERE` condition.
/// - Returns: The parameterized statement.
/// - Panics/Errors: Returns `Err` if `filter` names an unknown column.
pub(crate) fn select_first(table: &Table, filter: &Filter) -> Result<Statement> {
    let mut statement = select(table, filter)?;
    if let Some(pk) = table.columns.iter().find(|c| c.is_pk) {
        statement.sql += &format!(" ORDER BY {}", quote(&pk.name));
    }
    statement.sql += " LIMIT 1";
    Ok(statement)
}
