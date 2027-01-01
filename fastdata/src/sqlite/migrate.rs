use std::{fs, path::Path};
use rusqlite::{Connection, TransactionBehavior};
use crate::{ast::Table, comparator::diff, files, snapshot, sqlite::plan, Result};

/// Generates migrations for model types through the `Database` engine.
/// - `$model`: Model types; `in $dir;`: Optional project folder.
/// - No `models![...]` helper is required.
/// - Returns: The same as `make_migrations`.
/// - Panics/Errors: Returns `Err` as `make_migrations` does.
///
/// ```no_run
/// use fastdata::prelude::*;
/// # #[derive(Model)]
/// # struct User { #[pk] id: i64 }
/// # fn main() -> fastdata::Result<()> {
/// make_migrations!(User)?;
/// # Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! make_migrations {
    // Compatibility with callers that already have a Vec<Table>.
    (&$models:expr) => {
        $crate::Database::make_migrations(&$models, env!("CARGO_MANIFEST_DIR"))
    };
    (&$models:expr, $dir:expr) => {
        $crate::Database::make_migrations(&$models, $dir)
    };
    // Generate the schemas from model types; callers do not need models![...].
    (in $dir:expr; $($model:ty),+ $(,)?) => {
        $crate::Database::make_migrations(
            &[$(<$model as $crate::Model>::schema()),+],
            $dir,
        )
    };
    ($($model:ty),+ $(,)?) => {
        $crate::Database::make_migrations(
            &[$(<$model as $crate::Model>::schema()),+],
            env!("CARGO_MANIFEST_DIR"),
        )
    };
}

/// Applies migrations, using the caller's project folder when none is given.
/// - `$db`: A `Database`; `$dir`: Optional project folder.
/// - Returns: The same as `Database::migrate`.
/// - Panics/Errors: Returns `Err` as `Database::migrate` does.
///
/// ```no_run
/// # fn main() -> fastdata::Result<()> {
/// let mut db = fastdata::Database::open_in_memory()?;
/// fastdata::migrate!(db)?;
/// # Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! migrate {
    ($db:expr) => {
        $db.migrate(env!("CARGO_MANIFEST_DIR"))
    };
    ($db:expr, $dir:expr) => {
        $db.migrate($dir)
    };
}

/// Generates the next SQL migration file and snapshot from the diff between the latest snapshot and `models`.
/// - `models`: Current model table schemas to migrate toward.
/// - `project`: Root directory containing `migrations/` and `snapshots/` subdirectories.
/// - Returns: `Result<Option<String>>` (path to the created `.sql` file, or `None` if there are no schema changes).
/// - Panics/Errors: Returns `Err` if directory creation, file listing, version formatting, reading/writing files fails, or if `migrations/` and `snapshots/` file counts do not match.
///
/// ```ignore
/// # use crate::{ast::Table, migrate::make_migrations};
/// let models: Vec<Table> = Vec::new();
/// let _created = make_migrations(&models, ".");
/// ```
pub fn make_migrations(models: &[Table], project: impl AsRef<Path>) -> Result<Option<String>> {
    crate::Config::require()?;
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
    let snapshot_file = snapshots.join(format!("{}.json", files::format_version(count + 1)?));
    let temp_sql = migrations.join(format!(".{}.sql.tmp", files::format_version(count + 1)?));
    let temp_json = snapshots.join(format!(".{}.json.tmp", files::format_version(count + 1)?));
    fs::write(&temp_sql, plan(&old, models).join("\n") + "\n")?;
    fs::write(&temp_json, serde_json::to_vec_pretty(&ops)?)?;
    fs::rename(&temp_sql, &file)?;
    if let Err(error)=fs::rename(&temp_json,&snapshot_file) { let _=fs::remove_file(&file); let _=fs::remove_file(&temp_json); return Err(error.into()); }
    Ok(Some(file.display().to_string()))
}

/// Applies all unapplied `.sql` migrations in `migrations/` to the SQLite connection in sorted order.
/// - `conn`: Mutable SQLite connection on which `_migrations` tracking and migration SQL are executed.
/// - `project`: Root directory containing the `migrations/` subdirectory.
/// - Returns: `Result<Vec<String>>` (filenames of migrations newly applied during this call).
/// - Panics/Errors: Returns `Err` if creating `_migrations`, listing/reading migration files, acquiring an immediate transaction, executing migration SQL, or recording the migration fails.
///
/// ```ignore
/// # use rusqlite::Connection;
/// # use crate::migrate::migrate;
/// let mut conn = Connection::open_in_memory().unwrap();
/// let _applied = migrate(&mut conn, ".");
/// ```
pub fn migrate(conn: &mut Connection, project: impl AsRef<Path>) -> Result<Vec<String>> {
    crate::Config::require()?;
    conn.execute_batch("CREATE TABLE IF NOT EXISTS _migrations (name TEXT PRIMARY KEY)")?;
    let mut applied = Vec::new();
    let migrations = project.as_ref().join("migrations");
    fs::create_dir_all(&migrations)?;
    for file in files::sorted(&migrations, "sql")? {
        let name = file.file_name().ok_or("nombre inválido")?.to_string_lossy().into_owned();
        // se comprueba con el bloqueo tomado: dos procesos no aplican lo mismo
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let done: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM _migrations WHERE name = ?1)", [&name], |r| r.get(0))?;
        if done { continue; }
        tx.execute_batch(&fs::read_to_string(&file)?).map_err(|e| format!("{name}: {e}"))?;
        tx.execute("INSERT INTO _migrations (name) VALUES (?1)", [&name])?;
        tx.commit()?;
        applied.push(name);
    }
    Ok(applied)
}
