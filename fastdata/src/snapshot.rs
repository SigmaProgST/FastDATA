//! Tamper-evident migration history.
//!
//! Each snapshot is *sealed*: it stores the hash of its SQL file, the hash of the
//! previous snapshot and a seal over its own content, so accidental or unreviewed
//! edits anywhere in the chain are detected. This is an integrity check, not a
//! signature: someone able to rewrite the whole chain can reseal it, so keep
//! `migrations/` and `snapshots/` under version control.
//!
//! Snapshots written before sealing existed (a bare JSON array) are still read,
//! but only before the first sealed one.
use crate::{Result, ast::Table, comparator::SchemaOperation, files};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const FORMAT: u8 = 2;

/// On-disk layout of a sealed snapshot.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sealed {
    format: u8,
    previous: Option<String>,
    sql_sha256: String,
    operations: Vec<SchemaOperation>,
    seal: String,
}

impl Sealed {
    /// Hashes every field except the seal itself.
    fn compute_seal(&self) -> Result<String> {
        let content = (
            self.format,
            &self.previous,
            &self.sql_sha256,
            &self.operations,
        );
        Ok(checksum(&serde_json::to_string(&content)?))
    }
}

/// Verified migration history of a project.
#[derive(Default)]
pub struct History {
    /// Schema obtained by replaying every snapshot.
    pub schema: Vec<Table>,
    /// Operations of the most recent migration.
    pub latest: Vec<SchemaOperation>,
    /// Expected SQL checksum of each version; `None` for legacy snapshots.
    pub sql_checksums: Vec<Option<String>>,
    /// Hash of the most recent snapshot file.
    head: Option<String>,
}

impl History {
    /// Number of migrations recorded.
    pub fn len(&self) -> usize {
        self.sql_checksums.len()
    }

    /// Loads and verifies every snapshot of `project` together with its SQL file.
    /// - `project`: Root directory containing `migrations/` and `snapshots/`.
    /// - Returns: `Result<History>` (replayed schema and the data needed to extend the chain).
    /// - Panics/Errors: Returns `Err` on a gap in the numbering, a broken chain or seal,
    ///   an SQL file that no longer matches, an unsealed snapshot after a sealed one,
    ///   or any read/parse failure.
    pub fn load(project: &Path) -> Result<Self> {
        let migrations = project.join("migrations");
        let mut history = Self::default();
        let mut sealed_seen = false;

        for (index, file) in files::sorted(&project.join("snapshots"), "json")?
            .into_iter()
            .enumerate()
        {
            let version = files::format_version(index + 1)?;
            let reject = |reason: &str| format!("snapshot {version}: {reason}");
            if file.file_stem().is_none_or(|stem| stem != version.as_str()) {
                return Err(reject("la numeración tiene huecos o nombres ajenos").into());
            }
            let text = fs::read_to_string(&file)?;

            let (operations, sql_checksum) = if text.trim_start().starts_with('[') {
                if sealed_seen {
                    return Err(reject("sin sello después de uno sellado").into());
                }
                (serde_json::from_str(&text)?, None)
            } else {
                let sealed: Sealed =
                    serde_json::from_str(&text).map_err(|e| reject(&e.to_string()))?;
                if sealed.format != FORMAT {
                    return Err(reject("formato no soportado").into());
                }
                if sealed.seal != sealed.compute_seal()? {
                    return Err(reject("fue modificado (sello inválido)").into());
                }
                if sealed.previous != history.head {
                    return Err(reject("la cadena con el anterior está rota").into());
                }
                let sql = fs::read_to_string(migrations.join(format!("{version}.sql")))
                    .map_err(|e| reject(&format!("no se pudo leer su SQL: {e}")))?;
                if sealed.sql_sha256 != checksum(&sql) {
                    return Err(reject("su archivo .sql fue modificado").into());
                }
                sealed_seen = true;
                (sealed.operations, Some(sealed.sql_sha256))
            };

            history.latest.clone_from(&operations);
            operations
                .into_iter()
                .for_each(|op| op.apply(&mut history.schema));
            history.sql_checksums.push(sql_checksum);
            history.head = Some(checksum(&text));
        }
        Ok(history)
    }

    /// Serializes the next sealed snapshot of the chain.
    /// - `sql`: Content of the SQL file generated for this version.
    /// - `operations`: Schema operations of this version.
    /// - Returns: `Result<String>` (pretty-printed JSON).
    /// - Panics/Errors: Returns `Err` if serialization fails.
    pub fn seal(&self, sql: &str, operations: Vec<SchemaOperation>) -> Result<String> {
        let mut sealed = Sealed {
            format: FORMAT,
            previous: self.head.clone(),
            sql_sha256: checksum(sql),
            operations,
            seal: String::new(),
        };
        sealed.seal = sealed.compute_seal()?;
        Ok(serde_json::to_string_pretty(&sealed)?)
    }
}

/// SHA-256 in hexadecimal. Line endings are normalized so that a Git checkout
/// with CRLF conversion does not count as tampering.
pub fn checksum(text: &str) -> String {
    Sha256::digest(text.replace("\r\n", "\n"))
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
