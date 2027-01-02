use crate::ast::{Column, Table};
use serde::{Deserialize, Serialize};

/// Represents a single schema migration operation between two table states.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SchemaOperation {
    Create(Table),
    RenameTable {
        from: String,
        to: String,
    },
    Drop(String),
    AddColumn {
        table: String,
        column: Column,
    },
    DropColumn {
        table: String,
        column_name: String,
    },
    /// Replaces a column matching `new.name` while preserving `old` for reference or rollback.
    AlterColumn {
        table: String,
        old: Column,
        new: Column,
    },
}

impl SchemaOperation {
    /// Applies this schema operation in place to the given list of tables.
    /// - `schema`: Mutable slice-backed list of tables to mutate.
    /// - Returns: `()` (modifies `schema` in place; no-op if target table or column is missing).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::ast::{Column, Table};
    /// # use crate::schema::SchemaOperation;
    /// let mut schema: Vec<Table> = Vec::new();
    /// let op = SchemaOperation::Drop("users".to_string());
    /// op.apply(&mut schema);
    /// assert!(schema.is_empty());
    /// ```
    pub fn apply(self, schema: &mut Vec<Table>) {
        match self {
            Self::Create(t) => schema.push(t),
            Self::RenameTable { from, to } => {
                if let Some(t) = schema.iter_mut().find(|t| t.name == from) {
                    t.name = to;
                }
            }
            Self::Drop(name) => schema.retain(|t| t.name != name),
            Self::AddColumn { table, column } => {
                if let Some(t) = schema.iter_mut().find(|t| t.name == table) {
                    t.columns.push(column);
                }
            }
            Self::DropColumn { table, column_name } => {
                if let Some(t) = schema.iter_mut().find(|t| t.name == table) {
                    t.columns.retain(|c| c.name != column_name);
                }
            }
            Self::AlterColumn { table, new, .. } => {
                if let Some(c) = schema
                    .iter_mut()
                    .filter(|t| t.name == table)
                    .flat_map(|t| &mut t.columns)
                    .find(|c| c.name == new.name)
                {
                    *c = new;
                }
            }
        }
    }
}

/// Computes the sequence of schema operations needed to transform `old` into `new`.
/// - `old`: Baseline list of tables.
/// - `new`: Target list of tables.
/// - Returns: `Vec<SchemaOperation>` (operations ordered as creates/alters, then drops).
/// - Panics/Errors: None.
pub fn diff(old: &[Table], new: &[Table]) -> Vec<SchemaOperation> {
    let mut ops = Vec::new();
    // A table that disappears while an identical one appears is a rename.
    let mut renamed: Vec<(&str, &str)> = Vec::new();
    for gone in old.iter().filter(|t| find_table(new, &t.name).is_none()) {
        let target = new.iter().find(|n| {
            n.columns == gone.columns
                && find_table(old, &n.name).is_none()
                && !renamed.iter().any(|(_, to)| *to == n.name)
        });
        if let Some(target) = target {
            renamed.push((&gone.name, &target.name));
            ops.push(SchemaOperation::RenameTable {
                from: gone.name.clone(),
                to: target.name.clone(),
            });
        }
    }
    for table in new
        .iter()
        .filter(|t| !renamed.iter().any(|(_, to)| *to == t.name))
    {
        match find_table(old, &table.name) {
            Some(previous) => ops.extend(diff_columns(previous, table)),
            None => ops.push(SchemaOperation::Create(table.clone())),
        }
    }
    for table in old
        .iter()
        .filter(|t| !renamed.iter().any(|(from, _)| *from == t.name))
    {
        if find_table(new, &table.name).is_none() {
            ops.push(SchemaOperation::Drop(table.name.clone()));
        }
    }
    ops
}

/// Searches a slice of tables for the first table matching `name`.
/// - `tables`: Slice of tables to search.
/// - `name`: Exact table name to match.
/// - Returns: `Option<&'a Table>` (`Some` if found, `None` otherwise).
/// - Panics/Errors: None.
fn find_table<'a>(tables: &'a [Table], name: &str) -> Option<&'a Table> {
    tables.iter().find(|t| t.name == name)
}

/// Searches a table's columns for the first column matching `name`.
/// - `table`: Table whose columns are searched.
/// - `name`: Exact column name to match.
/// - Returns: `Option<&'a Column>` (`Some` if found, `None` otherwise).
/// - Panics/Errors: None.
fn find_column<'a>(table: &'a Table, name: &str) -> Option<&'a Column> {
    table.columns.iter().find(|c| c.name == name)
}

/// Computes column-level operations needed to transform `old` into `new`.
/// - `old`: Baseline table definition.
/// - `new`: Target table definition.
/// - Returns: `Vec<SchemaOperation>` (add/alter operations followed by drop operations).
/// - Panics/Errors: None.
fn diff_columns(old: &Table, new: &Table) -> Vec<SchemaOperation> {
    let mut ops = Vec::new();
    let table_name = new.name.clone();

    for col in &new.columns {
        match find_column(old, &col.name) {
            None => ops.push(SchemaOperation::AddColumn {
                table: table_name.clone(),
                column: col.clone(),
            }),
            Some(prev) if prev != col => ops.push(SchemaOperation::AlterColumn {
                table: table_name.clone(),
                old: prev.clone(),
                new: col.clone(),
            }),
            Some(_) => {}
        }
    }

    for col in &old.columns {
        if find_column(new, &col.name).is_none() {
            ops.push(SchemaOperation::DropColumn {
                table: table_name.clone(),
                column_name: col.name.clone(),
            });
        }
    }

    ops
}
