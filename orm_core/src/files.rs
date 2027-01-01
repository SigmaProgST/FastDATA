use std::{fs, path::{Path, PathBuf}};
use crate::Result;

/// Collects and sorts all entries in `dir` matching the given file extension.
/// - `dir`: Directory path to scan (non-recursive).
/// - `extension`: File extension to match without a leading dot (e.g., `"sql"`).
/// - Returns: `Result<Vec<PathBuf>>` (lexicographically sorted list of matching paths).
/// - Panics/Errors: Returns `Err` if reading `dir` or any directory entry fails.
///
/// ```ignore
/// # use std::path::Path;
/// # use crate::sorted;
/// let _files = sorted(Path::new("."), "rs");
/// ```
pub fn sorted(dir: &Path, extension: &str) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == extension) { found.push(path); }
    }
    found.sort();
    Ok(found)
}

/// Formats a 1-based migration number into a 4-character sortable version string.
/// - `n`: Migration sequence number (`1..=9999` maps to `0001..=9999`; `10000+` maps to `A001..=Z999`).
/// - Returns: `Result<String>` (zero-padded numeric string or letter-prefixed string).
/// - Panics/Errors: Returns `Err` if `n == 0` or if `n` exceeds the maximum version `Z999`.
///
/// ```ignore
/// # use crate::format_version;
/// assert_eq!(format_version(1).unwrap(), "0001");
/// assert_eq!(format_version(10000).unwrap(), "A001");
/// ```
pub fn format_version(n: usize) -> Result<String> {
    if n == 0 {
        return Err("el número de migración debe ser mayor a 0".into());
    }
    if n <= 9999 {
        return Ok(format!("{n:04}"));
    }

    let offset = n - 10000;
    let letter_idx = offset / 999;
    let num = (offset % 999) + 1;

    if letter_idx >= 26 {
        return Err("se alcanzó el límite máximo de migraciones (Z999)".into());
    }

    let letter = (b'A' + letter_idx as u8) as char;
    Ok(format!("{letter}{num:03}"))
}