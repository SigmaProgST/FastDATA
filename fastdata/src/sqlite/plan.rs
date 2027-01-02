//! Translates schema operations into SQLite statements.
//!
//! *What* changed is decided only by [`crate::comparator`]; this module decides *how*
//! SQLite performs it.
use super::{ddl, dml, quote};
use crate::{
    Column, ColumnType, Table,
    comparator::{SchemaOperation, diff},
};
use std::collections::HashSet;

/// Computes the SQL statements needed to migrate a SQLite schema from `old` to `new`.
/// - `old`: Baseline slice of table definitions.
/// - `new`: Target slice of table definitions.
/// - Returns: `Vec<String>` (ordered DDL/DML statements: renames, creates/changes, and drops).
/// - Panics/Errors: None.
pub fn plan(old: &[Table], new: &[Table]) -> Vec<String> {
    translate(&diff(old, new), old, new)
}

/// Translates operations already computed by `diff(old, new)`.
/// - `operations`: Result of the comparison.
/// - `old`, `new`: The schemas that were compared, needed to rebuild tables.
/// - Returns: `Vec<String>` (statements in operation order).
/// - Panics/Errors: None.
pub(crate) fn translate(
    operations: &[SchemaOperation],
    old: &[Table],
    new: &[Table],
) -> Vec<String> {
    let mut out = Vec::new();
    // SQLite changes a table once, however many of its columns differ.
    let mut changed = HashSet::new();
    for operation in operations {
        match operation {
            SchemaOperation::RenameTable { from, to } => out.push(ddl::rename_table(from, to)),
            SchemaOperation::Create(table) => out.push(ddl::create(table, &table.name)),
            SchemaOperation::Drop(name) => out.push(ddl::drop_table(name)),
            SchemaOperation::AddColumn { table, .. }
            | SchemaOperation::DropColumn { table, .. }
            | SchemaOperation::AlterColumn { table, .. } => {
                let find = |tables: &'_ [Table]| tables.iter().position(|t| &t.name == table);
                if let (true, Some(before), Some(after)) =
                    (changed.insert(table), find(old), find(new))
                {
                    out.extend(change(&old[before], &new[after]));
                }
            }
        }
    }
    out
}

/// Alters an existing table using `ADD COLUMN` when safe, or a full rebuild otherwise.
/// - `before`: Existing table definition.
/// - `after`: Target table definition.
/// - Returns: `Vec<String>` (`ALTER TABLE ADD COLUMN` statements or table rebuild statements).
/// - Panics/Errors: None.
fn change(before: &Table, after: &Table) -> Vec<String> {
    let added: Vec<&Column> = after
        .columns
        .iter()
        .filter(|c| !before.columns.iter().any(|p| p.name == c.name))
        .collect();
    let untouched = before.columns.iter().all(|p| after.columns.contains(p));

    if untouched
        && added
            .iter()
            .all(|c| c.is_nullable && !c.is_unique && !c.is_pk)
    {
        return added
            .iter()
            .map(|c| ddl::add_column(&after.name, c))
            .collect();
    }
    rebuild(before, after)
}

/// Value that existing rows receive when a column becomes mandatory.
/// - `column`: Column in the target schema.
/// - Returns: `Option<&'static str>` (SQL literal, or `None` for nullable columns and
///   primary keys, which need no value).
/// - Panics/Errors: None.
pub fn backfill_value(column: &Column) -> Option<&'static str> {
    if column.is_nullable || column.is_pk {
        return None;
    }
    Some(match column.col_type {
        ColumnType::Int | ColumnType::Bool | ColumnType::Any => "0",
        ColumnType::Float => "0.0",
        ColumnType::Text => "''",
        ColumnType::Blob => "X''",
    })
}

/// Generates a SQLite table rebuild (create temporary table, copy rows, drop old, rename).
///
/// A column that is new and mandatory, or stops being nullable, is filled with
/// [`backfill_value`] so that tables with rows can be migrated. No `DEFAULT` is left
/// in the schema: later inserts must still provide the field.
/// - `before`: Existing table definition.
/// - `after`: Target table definition.
/// - Returns: `Vec<String>` (ordered statements replacing the table through `__new_{name}`).
/// - Panics/Errors: None.
fn rebuild(before: &Table, after: &Table) -> Vec<String> {
    let temporary = format!("__new_{}", after.name);
    let mut kept = false;
    let mut copied: Vec<(&str, String)> = Vec::new();
    for column in &after.columns {
        let name = column.name.as_str();
        let fill = backfill_value(column);
        match before.columns.iter().find(|p| p.name == column.name) {
            Some(previous) => {
                kept = true;
                let value = match fill {
                    Some(fill) if previous.is_nullable => {
                        format!("COALESCE({}, {fill})", quote(name))
                    }
                    _ => quote(name),
                };
                copied.push((name, value));
            }
            None => copied.extend(fill.map(|fill| (name, fill.to_string()))),
        }
    }
    let mut out = vec![ddl::create(after, &temporary)];
    if kept {
        out.push(dml::copy_rows(&after.name, &temporary, &copied));
    }
    // Dropping the table forgets its AUTOINCREMENT counter, which would reuse deleted ids.
    if [before, after]
        .iter()
        .all(|t| t.columns.iter().any(|c| c.autoincrement))
    {
        let text = |name: &str| format!("'{}'", name.replace('\'', "''"));
        let (new, old) = (text(&temporary), text(&after.name));
        out.push(format!("DELETE FROM sqlite_sequence WHERE name = {new};"));
        out.push(format!(
            "INSERT INTO sqlite_sequence (name, seq) SELECT {new}, seq FROM sqlite_sequence WHERE name = {old};"
        ));
    }
    out.push(ddl::drop_table(&after.name));
    out.push(ddl::rename_table(&temporary, &after.name));
    out
}
