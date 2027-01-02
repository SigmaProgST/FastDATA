//! SELECT statement builder.
use super::{Filter, Statement, column, quote};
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
    let mut params = Vec::new();
    let mut sql = select_from(table);
    sql.push_str(" WHERE ");
    filter.render(table, &mut sql, &mut params)?;
    Ok(Statement { sql, params })
}

/// Builds `SELECT <declared columns> FROM <table>`.
fn select_from(table: &Table) -> String {
    let columns: Vec<String> = table.columns.iter().map(|c| quote(&c.name)).collect();
    format!("SELECT {} FROM {}", columns.join(", "), quote(&table.name))
}

/// Builds a `SELECT` of the row SQLite just inserted.
pub(crate) fn select_rowid(table: &Table, rowid: i64) -> Statement {
    Statement {
        sql: select_from(table) + " WHERE _rowid_ = ?",
        params: vec![crate::Value::Int(rowid)],
    }
}

/// Builds a `SELECT` with ordering and limit.
/// - `table`: Target schema; `filter`: `WHERE` condition.
/// - `order`: Columns to sort by, `true` meaning descending.
/// - `limit`: Maximum number of rows.
/// - Returns: The parameterized statement.
/// - Panics/Errors: Returns `Err` if `filter` or `order` names an unknown column.
pub(crate) fn select_ordered(
    table: &Table,
    filter: &Filter,
    order: &[(String, bool)],
    limit: Option<usize>,
) -> Result<Statement> {
    let mut statement = select(table, filter)?;
    for (index, (name, descending)) in order.iter().enumerate() {
        statement
            .sql
            .push_str(if index == 0 { " ORDER BY " } else { ", " });
        statement.sql.push_str(&column(table, name)?);
        statement
            .sql
            .push_str(if *descending { " DESC" } else { " ASC" });
    }
    if let Some(n) = limit {
        statement.sql.push_str(&format!(" LIMIT {n}"));
    }
    Ok(statement)
}

/// Ordering used by `first` when the caller gave none: the primary key, if any.
pub(crate) fn primary_key_order(table: &Table) -> Vec<(String, bool)> {
    table
        .columns
        .iter()
        .filter(|c| c.is_pk)
        .map(|c| (c.name.clone(), false))
        .collect()
}
