use std::{fs, path::Path};
use crate::{ast::Table, comparator::SchemaOperation, files, Result};

/// Reconstructs the current table schema by replaying all sorted JSON snapshot files in `dir`.
/// - `dir`: Directory path containing sequential `.json` snapshot files.
/// - Returns: `Result<Vec<Table>>` (resulting schema state after applying all snapshot operations).
/// - Panics/Errors: Returns `Err` if listing `dir`, reading a snapshot file, or deserializing its JSON fails.
///
/// ```ignore
/// # use std::path::Path;
/// # use crate::snapshot::load;
/// let _schema = load(Path::new("snapshots"));
/// ```
pub fn load(dir: &Path) -> Result<Vec<Table>> {
    let mut schema = Vec::new();
    for file in files::sorted(dir, "json")? {
        let ops: Vec<SchemaOperation> = serde_json::from_str(&fs::read_to_string(file)?)?;
        ops.into_iter().for_each(|op| op.apply(&mut schema));
    }
    Ok(schema)
}

/// Serializes and writes a list of schema operations to a versioned JSON snapshot file in `dir`.
/// - `dir`: Target directory where the snapshot file will be created.
/// - `number`: 1-based migration sequence number formatted via `files::format_version`.
/// - `ops`: Slice of schema operations to persist as pretty-printed JSON.
/// - Returns: `Result<()>` (unit on success).
/// - Panics/Errors: Returns `Err` if formatting `number`, serializing `ops`, or writing the file fails.
///
/// ```ignore
/// # use std::path::Path;
/// # use crate::{comparator::SchemaOperation, snapshot::save};
/// let ops: Vec<SchemaOperation> = Vec::new();
/// let _res = save(Path::new("snapshots"), 1, &ops);
/// ```
pub fn save(dir: &Path, number: usize, ops: &[SchemaOperation]) -> Result<()> {
    let file = dir.join(format!("{}.json", files::format_version(number)?));
    fs::write(file, serde_json::to_string_pretty(ops)?)?;
    Ok(())
}
