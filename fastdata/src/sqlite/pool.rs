//! One reusable connection per thread for the static model API.
//!
//! Opening SQLite and applying pragmas on every `User::all()` costs far more than
//! the query itself, so the connection and its prepared statements are kept.
use crate::{Config, Database, Result, sqlite::flush};
use std::{
    cell::RefCell,
    fs,
    path::{Path, PathBuf},
};

/// Identity of the database file, so a deleted or replaced file is reopened.
#[derive(PartialEq)]
struct FileId(PathBuf, u64, u64);

impl FileId {
    /// `path` is already absolute, so a single `stat` is enough.
    fn of(path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        #[cfg(unix)]
        let (device, id) = {
            use std::os::unix::fs::MetadataExt;
            (metadata.dev(), metadata.ino())
        };
        #[cfg(not(unix))]
        let (device, id) = (
            0,
            metadata
                .created()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_nanos() as u64,
        );
        Some(Self(path.to_path_buf(), device, id))
    }
}

thread_local! {
    static IDLE: RefCell<Option<(FileId, Database)>> = const { RefCell::new(None) };
}

/// Runs `work` on this thread's connection to the configured database.
/// - `work`: Operation to run.
/// - Returns: The closure result.
/// - Panics/Errors: Returns `Err` if the configuration is invalid, the database cannot be opened, or `work` fails.
pub(crate) fn with<T>(work: impl FnOnce(&mut Database) -> Result<T>) -> Result<T> {
    // The configuration is checked every time, so changing it takes effect at once.
    run(&Config::load()?.path_database, work)
}

/// Like [`with`], then schedules the committed changes to be copied from the WAL
/// into the database file, without making the caller wait. See [`flush`].
pub(crate) fn write<T>(work: impl FnOnce(&mut Database) -> Result<T>) -> Result<T> {
    let path = Config::load()?.path_database;
    let value = run(&path, work)?;
    flush::schedule(&path);
    Ok(value)
}

fn run<T>(path: &Path, work: impl FnOnce(&mut Database) -> Result<T>) -> Result<T> {
    // Taken out while in use, so a nested call simply opens its own connection.
    let idle = IDLE
        .take()
        .filter(|(id, _)| FileId::of(path).as_ref() == Some(id));
    let (id, mut db) = match idle {
        Some((id, db)) => (Some(id), db),
        None => {
            let db = Database::connect_to(path)?;
            // Copies whatever a process that was killed left in the WAL.
            flush::schedule(path);
            (FileId::of(path), db)
        }
    };
    let result = work(&mut db);
    if let Some(id) = id {
        IDLE.set(Some((id, db)));
    }
    result
}
