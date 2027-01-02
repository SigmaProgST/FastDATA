//! INSERT, UPDATE, and DELETE statement builders. They only construct SQL statements without executing them.
use super::{Filter, Statement, column, quote};
use crate::{Result, Table, Value};

/// Builds an `INSERT INTO ... SELECT ...` statement that copies rows between tables.
/// - `from`, `to`: Source and destination table names.
/// - `columns`: `(destination_column, source_expression)` pairs. Expressions must be
///   built by FastDATA itself (quoted identifiers or constants), never from user input.
/// - Returns: `String` (SQL statement ending with a semicolon).
/// - Panics/Errors: None.
pub(crate) fn copy_rows(from: &str, to: &str, columns: &[(&str, String)]) -> String {
    let names: Vec<String> = columns.iter().map(|(name, _)| quote(name)).collect();
    let values: Vec<&str> = columns.iter().map(|(_, value)| value.as_str()).collect();
    format!(
        "INSERT INTO {} ({}) SELECT {} FROM {};",
        quote(to),
        names.join(", "),
        values.join(", "),
        quote(from)
    )
}

/// Builds a parameterized `INSERT INTO` statement for `table` using the provided column-value pairs.
/// - `table`: Target table schema used to validate column names.
/// - `values`: Non-empty slice of `(column_name, value)` pairs to insert.
/// - Returns: `Result<Statement>` (SQL text with `?` placeholders and cloned bound parameters).
/// - Panics/Errors: Returns `Err` if `values` is empty or if any column name does not exist in `table`.
///
/// ```ignore
/// # use crate::{Table, Value, sqlite::dml::insert};
/// # fn example(table: &Table, values: &[(&str, Value)]) {
/// let _stmt = insert(table, values);
/// # }
/// ```
pub fn insert(table: &Table, values: &[(&str, Value)]) -> Result<Statement> {
    if values.is_empty() {
        return Err("insert sin valores".into());
    }
    let cols = values
        .iter()
        .map(|(c, _)| column(table, c))
        .collect::<Result<Vec<_>>>()?;
    let marks = vec!["?"; values.len()].join(", ");
    Ok(Statement {
        sql: format!(
            "INSERT INTO {} ({}) VALUES ({marks})",
            quote(&table.name),
            cols.join(", ")
        ),
        params: values.iter().map(|(_, v)| v.clone()).collect(),
    })
}

/// Builds a parameterized `UPDATE` statement for `table` setting `values` on rows matching `filter`.
/// - `table`: Target table schema used to validate column names in `values` and `filter`.
/// - `values`: Non-empty slice of `(column_name, value)` pairs to update.
/// - `filter`: Condition rendered into the `WHERE` clause.
/// - Returns: `Result<Statement>` (SQL text and bound parameters in `SET` then `WHERE` order).
/// - Panics/Errors: Returns `Err` if `values` is empty, a column does not exist in `table`, or rendering `filter` fails.
///
/// ```ignore
/// # use crate::{Table, Value, sqlite::{Filter, dml::update}};
/// # fn example(table: &Table, values: &[(&str, Value)], filter: &Filter) {
/// let _stmt = update(table, values, filter);
/// # }
/// ```
pub fn update(table: &Table, values: &[(&str, Value)], filter: &Filter) -> Result<Statement> {
    if values.is_empty() {
        return Err("update sin valores".into());
    }
    let mut params = Vec::new();
    let mut sets = Vec::new();
    for (name, value) in values {
        sets.push(format!("{} = ?", column(table, name)?));
        params.push(value.clone());
    }
    let mut sql = format!(
        "UPDATE {} SET {} WHERE ",
        quote(&table.name),
        sets.join(", ")
    );
    filter.render(table, &mut sql, &mut params)?;
    Ok(Statement { sql, params })
}

/// Builds a parameterized `DELETE FROM` statement for `table` removing rows matching `filter`.
/// - `table`: Target table schema used to validate column names referenced in `filter`.
/// - `filter`: Condition rendered into the `WHERE` clause.
/// - Returns: `Result<Statement>` (SQL text and bound parameters for the `WHERE` condition).
/// - Panics/Errors: Returns `Err` if rendering `filter` fails (e.g., unknown column).
///
/// ```ignore
/// # use crate::{Table, sqlite::{Filter, dml::delete}};
/// # fn example(table: &Table, filter: &Filter) {
/// let _stmt = delete(table, filter);
/// # }
/// ```
pub fn delete(table: &Table, filter: &Filter) -> Result<Statement> {
    let mut params = Vec::new();
    let mut sql = format!("DELETE FROM {} WHERE ", quote(&table.name));
    filter.render(table, &mut sql, &mut params)?;
    Ok(Statement { sql, params })
}
