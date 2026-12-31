use std::{fs, path::Path};
use rusqlite::Connection;
use crate::{ast::Table, comparator::diff, files, snapshot, sqlite::plan, Result};

pub fn make_migrations(models: &[Table], project: impl AsRef<Path>) -> Result<Option<String>> {
    let migrations = project.as_ref().join("migrations");
    let snapshots = project.as_ref().join("snapshots");
    fs::create_dir_all(&migrations)?;
    fs::create_dir_all(&snapshots)?;

    let count = files::sorted(&snapshots, "json")?.len();
    if count != files::sorted(&migrations, "sql")?.len() {
        return Err("migrations/ y snapshots/ no coinciden".into());
    }
    let old = snapshot::load(&snapshots)?;
    let ops = diff(&old, models);
    if ops.is_empty() { return Ok(None); }

    let file = migrations.join(format!("{}.sql", files::format_version(count + 1)?));
    fs::write(&file, plan(&old, models).join("\n") + "\n")?;
    snapshot::save(&snapshots, count + 1, &ops)?;
    Ok(Some(file.display().to_string()))
}

pub fn migrate(conn: &mut Connection, project: impl AsRef<Path>) -> Result<Vec<String>> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS _migrations (name TEXT PRIMARY KEY)")?;
    let mut applied = Vec::new();
    for file in files::sorted(&project.as_ref().join("migrations"), "sql")? {
        let name = file.file_name().ok_or("nombre inválido")?.to_string_lossy().into_owned();
        let done: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM _migrations WHERE name = ?1)", [&name], |r| r.get(0))?;
        if done { continue; }
        let tx = conn.transaction()?;
        tx.execute_batch(&fs::read_to_string(&file)?).map_err(|e| format!("{name}: {e}"))?;
        tx.execute("INSERT INTO _migrations (name) VALUES (?1)", [&name])?;
        tx.commit()?;
        applied.push(name);
    }
    Ok(applied)
}