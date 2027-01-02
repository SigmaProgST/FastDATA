//! Filesystem primitives used by the migration history: listing, atomic writes and locking.
use crate::Result;
use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

/// Collects and sorts all entries in `dir` matching the given file extension.
/// - `dir`: Directory to scan (non-recursive); a missing directory counts as empty.
/// - `extension`: File extension to match without a leading dot (e.g., `"sql"`).
/// - Returns: `Result<Vec<PathBuf>>` (lexicographically sorted list of matching paths).
/// - Panics/Errors: Returns `Err` if reading `dir` or any directory entry fails.
pub fn sorted(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut found = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// Formats a 1-based migration number into a 4-character sortable version string.
/// - `n`: Migration sequence number (`1..=9999` maps to `0001..=9999`; `10000+` maps to `A001..=Z999`).
/// - Returns: `Result<String>` (zero-padded numeric string or letter-prefixed string).
/// - Panics/Errors: Returns `Err` if `n == 0` or if `n` exceeds the maximum version `Z999`.
pub fn format_version(n: usize) -> Result<String> {
    match n {
        0 => Err("el número de migración debe ser mayor a 0".into()),
        1..=9999 => Ok(format!("{n:04}")),
        _ => {
            let offset = n - 10000;
            let letter = offset / 999;
            if letter >= 26 {
                return Err("se alcanzó el límite máximo de migraciones (Z999)".into());
            }
            Ok(format!(
                "{}{:03}",
                (b'A' + letter as u8) as char,
                offset % 999 + 1
            ))
        }
    }
}

/// Publishes `contents` at `path` without ever exposing a half-written file or replacing one.
/// - `path`: Destination file, which must not exist yet.
/// - `contents`: Bytes to write, flushed to disk before the file becomes visible.
/// - Returns: `Result<()>` (unit once the file is in place).
/// - Panics/Errors: Returns `Err` if `path` already exists or any I/O step fails.
pub fn publish(path: &Path, contents: &[u8]) -> Result<()> {
    if path.exists() {
        return Err(format!("{} ya existe; no se sobrescribe", path.display()).into());
    }
    let temporary = path.with_extension("tmp");
    let written = File::create(&temporary)
        .and_then(|mut file| file.write_all(contents).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = written {
        let _ = fs::remove_file(&temporary);
        return Err(error.into());
    }
    Ok(())
}

/// Exclusive lock file, removed when dropped.
pub struct Lock(PathBuf);

impl Lock {
    /// Takes the lock so that only one process generates migrations at a time.
    /// - `path`: Lock file to create.
    /// - Returns: `Result<Lock>` (guard that releases the lock on drop).
    /// - Panics/Errors: Returns `Err` if the lock is already held or cannot be created.
    pub fn acquire(path: PathBuf) -> Result<Self> {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(_) => Ok(Self(path)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(format!(
                "otra migración está en curso; si no es así, borra {}",
                path.display()
            )
            .into()),
            Err(e) => Err(e.into()),
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
