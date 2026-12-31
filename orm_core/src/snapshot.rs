use std::{fs, path::Path};
use crate::{ast::Table, comparator::SchemaOperation, files, Result};

pub fn load(dir: &Path) -> Result<Vec<Table>> {
    let mut schema = Vec::new();
    for file in files::sorted(dir, "json")? {
        let ops: Vec<SchemaOperation> = serde_json::from_str(&fs::read_to_string(file)?)?;
        ops.into_iter().for_each(|op| op.apply(&mut schema));
    }
    Ok(schema)
}

pub fn save(dir: &Path, number: usize, ops: &[SchemaOperation]) -> Result<()> {
    let file = dir.join(format!("{}.json", files::format_version(number)?));
    fs::write(file, serde_json::to_string_pretty(ops)?)?;
    Ok(())
}
