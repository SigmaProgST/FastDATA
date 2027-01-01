//! Decides which SQL statements transform `old` into `new`.
use super::{ddl, dml};
use crate::{comparator::diff, Column, Table};

/// Computes the SQL statements needed to migrate a SQLite schema from `old` to `new`.
/// - `old`: Baseline slice of table definitions.
/// - `new`: Target slice of table definitions.
/// - Returns: `Vec<String>` (ordered DDL/DML statements: creates, changes/rebuilds, and drops).
/// - Panics/Errors: None.
///
/// ```ignore
/// # use crate::{Table, sqlite::plan};
/// let old: Vec<Table> = Vec::new();
/// let new: Vec<Table> = Vec::new();
/// assert!(plan(&old, &new).is_empty());
/// ```
pub fn plan(old: &[Table], new: &[Table]) -> Vec<String> {
    let mut out=Vec::new(); let mut renamed_old=Vec::new(); let mut renamed_new=Vec::new();
    for (oi,o) in old.iter().enumerate().filter(|(_,o)| !new.iter().any(|n|n.name==o.name)) {
        if let Some((ni,n))=new.iter().enumerate().find(|(ni,n)| !old.iter().any(|o|o.name==n.name) && !renamed_new.contains(ni) && o.columns==n.columns) {
            out.push(ddl::rename_table(&o.name,&n.name)); renamed_old.push(oi); renamed_new.push(ni);
        }
    }
    for (i,t) in new.iter().enumerate() { if renamed_new.contains(&i) { continue; } match old.iter().find(|p|p.name==t.name) { None=>out.push(ddl::create(t,&t.name)),Some(prev)=>out.extend(change(prev,t)) } }
    for (i,t) in old.iter().enumerate() { if !renamed_old.contains(&i) && !new.iter().any(|n|n.name==t.name) { out.push(ddl::drop_table(&t.name)); } }
    out
}

/// Plans SQL statements to alter an existing table `prev` into `t`, using `ADD COLUMN` when safe or a full rebuild otherwise.
/// - `prev`: Existing table definition.
/// - `t`: Target table definition.
/// - Returns: `Vec<String>` (empty if unchanged, `ALTER TABLE ADD COLUMN` statements, or table rebuild statements).
/// - Panics/Errors: None.
fn change(prev: &Table, t: &Table) -> Vec<String> {
    if diff(std::slice::from_ref(prev), std::slice::from_ref(t)).is_empty() {
        return Vec::new();
    }
    let existed = |c: &Column| prev.columns.iter().any(|p| p.name == c.name);
    let added: Vec<&Column> = t.columns.iter().filter(|c| !existed(c)).collect();
    let untouched = prev.columns.iter().all(|p| t.columns.contains(p));

    if untouched && added.iter().all(|c| c.is_nullable && !c.is_unique && !c.is_pk) {
        return added.iter().map(|c| ddl::add_column(&t.name, c)).collect();
    }
    rebuild(prev, t)
}

/// Generates a SQLite table rebuild sequence (create temp table, copy common rows, drop old, rename temp).
/// - `prev`: Existing table definition.
/// - `t`: Target table definition.
/// - Returns: `Vec<String>` (ordered statements replacing `t.name` via `__new_{name}`).
/// - Panics/Errors: None.
fn rebuild(prev: &Table, t: &Table) -> Vec<String> {
    let tmp = format!("__new_{}", t.name);
    let common: Vec<&str> = t.columns.iter()
        .filter(|c| prev.columns.iter().any(|p| p.name == c.name))
        .map(|c| c.name.as_str())
        .collect();
    let mut out = vec![ddl::create(t, &tmp)];
    if !common.is_empty() {
        out.push(dml::copy_rows(&t.name, &tmp, &common));
    }
    out.push(ddl::drop_table(&t.name));
    out.push(ddl::rename_table(&tmp, &t.name));
    out
}
