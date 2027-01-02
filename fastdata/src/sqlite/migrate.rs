//! Generates, verifies and applies migration files.
use crate::{
    Result,
    ast::Table,
    comparator::{SchemaOperation, diff},
    files::{self, Lock},
    snapshot::{History, checksum},
    sqlite::plan::translate,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use std::{collections::HashSet, fs, path::Path};

/// Result of a successful history verification.
#[derive(Debug, PartialEq)]
pub struct Integrity {
    /// Migrations protected by a seal.
    pub sealed: usize,
    /// Migrations created before sealing, which cannot be verified.
    pub legacy: usize,
}

/// Generates the next SQL migration and sealed snapshot from the difference between the history and `models`.
/// - `models`: Current model table schemas to migrate toward.
/// - `project`: Root directory containing `migrations/` and `snapshots/`.
/// - Returns: `Result<Option<String>>` (path to the created `.sql` file, or `None` if there are no schema changes).
/// - Panics/Errors: Returns `Err` if model names are invalid or repeated, the history fails
///   verification, another generation holds the lock, or an I/O step fails.
pub fn make_migrations(models: &[Table], project: impl AsRef<Path>) -> Result<Option<String>> {
    crate::Config::require()?;
    check_names(models)?;
    let project = project.as_ref();
    let migrations = project.join("migrations");
    let snapshots = project.join("snapshots");
    fs::create_dir_all(&migrations)?;
    fs::create_dir_all(&snapshots)?;
    let _lock = Lock::acquire(snapshots.join(".lock"))?;

    let history = load_matching(project)?;
    let operations = diff(&history.schema, models);
    if operations.is_empty() {
        return Ok(None);
    }

    let version = files::format_version(history.len() + 1)?;
    let sql_file = migrations.join(format!("{version}.sql"));
    let sql = translate(&operations, &history.schema, models).join("\n") + "\n";
    let snapshot = history.seal(&sql, operations)?;

    files::publish(&sql_file, sql.as_bytes())?;
    let snapshot_file = snapshots.join(format!("{version}.json"));
    if let Err(error) = files::publish(&snapshot_file, snapshot.as_bytes()) {
        let _ = fs::remove_file(&sql_file);
        return Err(error);
    }
    Ok(Some(sql_file.display().to_string()))
}

/// Verifies the whole migration history of a project without touching the database.
/// - `project`: Root directory containing `migrations/` and `snapshots/`.
/// - Returns: `Result<Integrity>` (how many migrations are sealed or legacy).
/// - Panics/Errors: Returns `Err` describing the first inconsistency found.
pub fn verify(project: impl AsRef<Path>) -> Result<Integrity> {
    let history = load_matching(project.as_ref())?;
    let sealed = history.sql_checksums.iter().flatten().count();
    Ok(Integrity {
        sealed,
        legacy: history.len() - sealed,
    })
}

/// Returns the operations of the most recent migration, used to warn about data loss.
/// - `project`: Root directory containing `migrations/` and `snapshots/`.
/// - Returns: `Result<Vec<SchemaOperation>>` (empty when there are no migrations).
/// - Panics/Errors: Returns `Err` if the history fails verification.
pub fn latest_operations(project: impl AsRef<Path>) -> Result<Vec<SchemaOperation>> {
    Ok(History::load(project.as_ref())?.latest)
}

/// Loads the history and requires one SQL file per snapshot.
fn load_matching(project: &Path) -> Result<History> {
    let history = History::load(project)?;
    if history.len() != files::sorted(&project.join("migrations"), "sql")?.len() {
        return Err("migrations/ y snapshots/ no coinciden".into());
    }
    Ok(history)
}

/// Rejects table names that would collide with each other or with FastDATA internals.
fn check_names(models: &[Table]) -> Result<()> {
    let mut seen = HashSet::new();
    for table in models {
        let name = table.name.to_ascii_lowercase();
        if name == "_migrations" || name.starts_with("__new_") || name.starts_with("sqlite_") {
            return Err(format!("nombre de tabla reservado: '{}'", table.name).into());
        }
        // SQLite compares identifiers without regard to ASCII case.
        if !seen.insert(name) {
            return Err(format!("tabla repetida: '{}'", table.name).into());
        }
    }
    Ok(())
}

/// Applies all pending `.sql` migrations in sorted order, each in its own immediate transaction.
/// - `conn`: Mutable SQLite connection holding the `_migrations` tracking table.
/// - `project`: Root directory containing `migrations/` and, optionally, `snapshots/`.
/// - Returns: `Result<Vec<String>>` (filenames of migrations newly applied during this call).
/// - Panics/Errors: Returns `Err` if the history fails verification, an already applied file
///   changed since it ran, or executing or recording a migration fails.
pub fn migrate(conn: &mut Connection, project: impl AsRef<Path>) -> Result<Vec<String>> {
    crate::Config::require()?;
    let project = project.as_ref();
    let files = files::sorted(&project.join("migrations"), "sql")?;
    let history = History::load(project)?;
    if history.len() != 0 && history.len() != files.len() {
        return Err("migrations/ y snapshots/ no coinciden".into());
    }
    prepare_tracking(conn)?;

    let mut applied = Vec::new();
    for (index, file) in files.iter().enumerate() {
        let name = file
            .file_name()
            .ok_or("nombre inválido")?
            .to_string_lossy()
            .into_owned();
        // The bytes that are verified are the same bytes that run.
        let sql = fs::read_to_string(file)?;
        let current = checksum(&sql);
        let expected = history.sql_checksums.get(index).and_then(Option::as_ref);
        if expected.is_some_and(|expected| *expected != current) {
            return Err(format!("{name}: no coincide con su snapshot").into());
        }

        // Checked while holding the write lock, so two processes never apply the same file.
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let recorded: Option<Option<String>> = tx
            .query_row(
                "SELECT checksum FROM _migrations WHERE name = ?1",
                [&name],
                |row| row.get(0),
            )
            .optional()?;
        match recorded {
            Some(Some(previous)) if previous != current => {
                return Err(format!("{name}: cambió después de haberse aplicado").into());
            }
            Some(Some(_)) => continue,
            // Applied by an older version: adopt the current checksum.
            Some(None) => {
                tx.execute(
                    "UPDATE _migrations SET checksum = ?2 WHERE name = ?1",
                    [&name, &current],
                )?;
            }
            None => {
                tx.execute_batch(&sql).map_err(|e| format!("{name}: {e}"))?;
                tx.execute(
                    "INSERT INTO _migrations (name, checksum) VALUES (?1, ?2)",
                    [&name, &current],
                )?;
                applied.push(name);
            }
        }
        tx.commit()?;
    }
    Ok(applied)
}

/// Creates the tracking table, upgrading the one from earlier versions.
fn prepare_tracking(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS _migrations (name TEXT PRIMARY KEY, checksum TEXT)",
    )?;
    let has_checksum: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('_migrations') WHERE name = 'checksum')",
        [],
        |row| row.get(0),
    )?;
    if !has_checksum {
        tx.execute_batch("ALTER TABLE _migrations ADD COLUMN checksum TEXT")?;
    }
    tx.commit()?;
    Ok(())
}
