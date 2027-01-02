//! Finds `#[derive(Model)]` structs by reading Rust source files, without compiling the project.
//!
//! A model missed here would look deleted to the migrator, so anything that
//! cannot be understood is an error instead of being skipped.
mod lexer;
mod parser;

use crate::{Result, Table};
use lexer::tokenize;
use parser::parse;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

/// Returns the table schema of every `#[derive(Model)]` struct found in the given files or directories.
/// - `paths`: Files or directories to scan recursively for `.rs` source files.
/// - Returns: `Result<Vec<Table>>` (one `Table` schema per discovered model).
/// - Panics/Errors: Returns `Err` if a path does not exist, a file cannot be read or parsed, two models share the same table name, or no models are found.
///
/// ```
/// # fn main() -> fastdata::Result<()> {
/// use std::path::PathBuf;
/// use fastdata::discover_models;
/// assert!(discover_models(&[PathBuf::from("nonexistent_models_dir")]).is_err());
/// # Ok(())
/// # }
/// ```
pub fn discover_models(paths: &[PathBuf]) -> Result<Vec<Table>> {
    let mut files = BTreeSet::new();
    for path in paths {
        if !path.exists() {
            return Err(format!("la ruta de modelos '{}' no existe", path.display()).into());
        }
        collect(path, &mut files)?;
    }

    let mut tables: Vec<Table> = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file)?;
        let found = parse(&tokenize(&source)).map_err(|e| format!("{}: {e}", file.display()))?;
        for table in found {
            if tables.iter().any(|t| t.name == table.name) {
                return Err(format!("hay dos modelos para la tabla '{}'", table.name).into());
            }
            tables.push(table);
        }
    }
    if tables.is_empty() {
        return Err("no se encontró ningún #[derive(Model)] en las rutas de [models]".into());
    }
    Ok(tables)
}

/// Recursively collects canonical paths of `.rs` files, skipping `target` and hidden directories.
/// - `path`: File or directory to inspect.
/// - `files`: Set receiving canonicalized `.rs` file paths to avoid duplicate reads.
/// - Returns: `Result<()>` (`Ok(())` once all matching files under `path` are added).
/// - Panics/Errors: Propagates filesystem errors from `canonicalize` or `read_dir`.
fn collect(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    if path.is_file() {
        // Canonical paths avoid reading a file twice when entries overlap.
        files.insert(path.canonicalize()?);
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let child = entry.path();
        if child.is_dir() {
            if name != "target" && !name.starts_with('.') {
                collect(&child, files)?;
            }
        } else if child.extension().is_some_and(|e| e == "rs") {
            collect(&child, files)?;
        }
    }
    Ok(())
}
