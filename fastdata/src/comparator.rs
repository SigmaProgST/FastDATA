use crate::ast::{Column, Table};
use serde::{Deserialize, Serialize};

/// Represents a single schema migration operation between two table states.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SchemaOperation {
    Create(Table),
    RenameTable { from: String, to: String },
    Drop(String),
    AddColumn { table: String, column: Column },
    DropColumn { table: String, column_name: String },
    /// Replaces a column matching `new.name` while preserving `old` for reference or rollback.
    AlterColumn { table: String, old: Column, new: Column },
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
            Self::RenameTable { from, to } => { if let Some(t)=schema.iter_mut().find(|t|t.name==from) { t.name=to; } },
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
///
/// ```ignore
/// # use crate::ast::Table;
/// # use crate::schema::diff;
/// let old: Vec<Table> = Vec::new();
/// let new: Vec<Table> = Vec::new();
/// let ops = diff(&old, &new);
/// assert!(ops.is_empty());
/// ```
pub fn diff(old: &[Table], new: &[Table]) -> Vec<SchemaOperation> {
    let mut ops=Vec::new();
    let mut renamed_old=Vec::new(); let mut renamed_new=Vec::new();
    for (oi,o) in old.iter().enumerate().filter(|(_,o)| !new.iter().any(|n|n.name==o.name)) {
        if let Some((ni,n))=new.iter().enumerate().find(|(ni,n)| !old.iter().any(|o|o.name==n.name) && !renamed_new.contains(ni) && o.columns==n.columns) {
            ops.push(SchemaOperation::RenameTable { from:o.name.clone(), to:n.name.clone() }); renamed_old.push(oi); renamed_new.push(ni);
        }
    }
    for (i,t) in new.iter().enumerate() {
        if renamed_new.contains(&i) { continue; }
        match find_table(old,&t.name) { Some(prev)=>ops.extend(diff_columns(prev,t)), None=>ops.push(SchemaOperation::Create(t.clone())) }
    }
    for (i,t) in old.iter().enumerate() { if !renamed_old.contains(&i) && find_table(new,&t.name).is_none() { ops.push(SchemaOperation::Drop(t.name.clone())); } }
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
#[cfg(test)]
mod rename_tests {
    use super::*;
    #[test]
    fn detects_table_rename_when_columns_match() {
        let col=Column { name:"id".into(), col_type:crate::ColumnType::Int, is_pk:true, is_nullable:false, is_unique:false, autoincrement:true };
        let old=Table { name:"old_users".into(), columns:vec![col.clone()] };
        let new=Table { name:"users".into(), columns:vec![col] };
        let ops=diff(&[old],&[new]);
        assert!(matches!(&ops[0],SchemaOperation::RenameTable{from,to} if from=="old_users" && to=="users"));
    }
}
