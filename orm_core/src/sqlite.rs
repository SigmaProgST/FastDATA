//! Dialecto SQLite (3.37+, tablas STRICT).
use crate::{ast::{Column, ColumnType, Table}, comparator::diff};

fn column_def(c: &Column) -> String {
    let ty = match c.col_type {
        ColumnType::Int | ColumnType::Bool => "INTEGER",
        ColumnType::Text => "TEXT",
        ColumnType::Float => "REAL",
    };
    let mut s = format!("\"{}\" {ty}", c.name);
    if !c.is_nullable { s += " NOT NULL"; }
    if c.is_pk { s += " PRIMARY KEY"; } else if c.is_unique { s += " UNIQUE"; }
    if c.autoincrement { s += " AUTOINCREMENT"; }
    s
}

fn create(t: &Table, name: &str) -> String {
    let cols = t.columns.iter().map(column_def).collect::<Vec<_>>();
    format!("CREATE TABLE \"{name}\" (\n    {}\n) STRICT;", cols.join(",\n    "))
}

pub fn plan(old: &[Table], new: &[Table]) -> Vec<String> {
    let mut out = Vec::new();
    for t in new {
        let Some(prev) = old.iter().find(|p| p.name == t.name) else {
            out.push(create(t, &t.name));
            continue;
        };
        if diff(std::slice::from_ref(prev), std::slice::from_ref(t)).is_empty() { continue; }
        let name = &t.name;
        let added: Vec<&Column> = t.columns.iter()
            .filter(|c| !prev.columns.iter().any(|p| p.name == c.name))
            .collect();
        let untouched = prev.columns.iter().all(|p| t.columns.contains(p));
        if untouched && added.iter().all(|c| c.is_nullable && !c.is_unique && !c.is_pk) {
            for c in added {
                out.push(format!("ALTER TABLE \"{name}\" ADD COLUMN {};", column_def(c)));
            }
            continue;
        }
        let tmp = format!("__new_{name}");
        let common: Vec<String> = t.columns.iter()
            .filter(|c| prev.columns.iter().any(|p| p.name == c.name))
            .map(|c| format!("\"{}\"", c.name))
            .collect();
        out.push(create(t, &tmp));
        if !common.is_empty() {
            let cols = common.join(", ");
            out.push(format!("INSERT INTO \"{tmp}\" ({cols}) SELECT {cols} FROM \"{name}\";"));
        }
        out.push(format!("DROP TABLE \"{name}\";"));
        out.push(format!("ALTER TABLE \"{tmp}\" RENAME TO \"{name}\";"));
    }
    for t in old.iter().filter(|t| !new.iter().any(|n| n.name == t.name)) {
        out.push(format!("DROP TABLE \"{}\";", t.name));
    }
    out
}
