use crate::ast::{Column, Table};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SchemaOperation {
    Create(Table),
    Drop(String),
    AddColumn { table: String, column: Column },
    DropColumn { table: String, column_name: String },
    AlterColumn { table: String, old: Column, new: Column },
}

impl SchemaOperation {
    pub fn apply(self, schema: &mut Vec<Table>) {
        match self {
            Self::Create(t) => schema.push(t),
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

pub fn diff(old: &[Table], new: &[Table]) -> Vec<SchemaOperation> {
    let mut ops = Vec::new();

    for table in new {
        let Some(prev) = find_table(old, &table.name) else {
            ops.push(SchemaOperation::Create(table.clone()));
            continue;
        };
        ops.extend(diff_columns(prev, table));
    }

    for table in old {
        if find_table(new, &table.name).is_none() {
            ops.push(SchemaOperation::Drop(table.name.clone()));
        }
    }

    ops
}

fn find_table<'a>(tables: &'a [Table], name: &str) -> Option<&'a Table> {
    tables.iter().find(|t| t.name == name)
}

fn find_column<'a>(table: &'a Table, name: &str) -> Option<&'a Column> {
    table.columns.iter().find(|c| c.name == name)
}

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