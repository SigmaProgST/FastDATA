use super::quote;
use crate::{Column, ColumnType, Table};

/// Maps a `ColumnType` to its SQLite representation.
/// - `t`: Input column type.
/// - Returns: `&'static str` (e.g., "INTEGER", "TEXT").
/// - Panics/Errors: None.
fn sql_type(t: &ColumnType) -> &'static str {
    match t {
        ColumnType::Int | ColumnType::Bool => "INTEGER",
        ColumnType::Text => "TEXT",
        ColumnType::Float => "REAL",
        ColumnType::Blob => "BLOB",
        ColumnType::Any => "ANY",
    }
}

/// Builds a SQL column definition including constraints.
/// - `c`: Column metadata.
/// - Returns: `String` containing the SQL fragment.
/// - Panics/Errors: None.
fn column_def(c: &Column) -> String {
    let name = quote(&c.name);
    let mut s = format!("{name} {}", sql_type(&c.col_type));
    if !c.is_nullable {
        s += " NOT NULL";
    }
    if c.is_pk {
        s += " PRIMARY KEY";
    } else if c.is_unique {
        s += " UNIQUE";
    }
    if c.autoincrement {
        s += " AUTOINCREMENT";
    }
    if c.col_type == ColumnType::Bool {
        s += &format!(" CHECK ({name} IN (0, 1))");
    }
    s
}

/// Generates a `CREATE TABLE` statement with `STRICT` mode.
/// - `t`: Table schema metadata.
/// - `name`: Identifier for the table.
/// - Returns: `String` with the full SQL statement.
/// - Panics/Errors: None.
pub fn create(t: &Table, name: &str) -> String {
    let cols: Vec<_> = t.columns.iter().map(column_def).collect();
    format!(
        "CREATE TABLE {} (\n    {}\n) STRICT;",
        quote(name),
        cols.join(",\n    ")
    )
}

/// Generates an `ALTER TABLE ... ADD COLUMN` statement.
/// - `table`: Target table name.
/// - `c`: New column metadata.
/// - Returns: `String` with the SQL statement.
/// - Panics/Errors: None.
pub fn add_column(table: &str, c: &Column) -> String {
    format!("ALTER TABLE {} ADD COLUMN {};", quote(table), column_def(c))
}

/// Generates a `DROP TABLE` statement.
/// - `table`: Table name to be dropped.
/// - Returns: `String` with the SQL statement.
/// - Panics/Errors: None.
pub fn drop_table(table: &str) -> String {
    format!("DROP TABLE {};", quote(table))
}

/// Generates an `ALTER TABLE ... RENAME TO` statement.
/// - `from`: Current table name.
/// - `to`: Destination table name.
/// - Returns: `String` with the SQL statement.
/// - Panics/Errors: None.
pub fn rename_table(from: &str, to: &str) -> String {
    format!("ALTER TABLE {} RENAME TO {};", quote(from), quote(to))
}
