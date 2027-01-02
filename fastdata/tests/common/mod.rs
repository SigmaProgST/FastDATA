//! Helpers shared by the integration tests.
#![allow(dead_code)]
use fastdata::{Database, Table};
use std::{
    ops::Deref,
    path::{Path, PathBuf},
};

/// Temporary project folder, removed when dropped.
pub struct Project(PathBuf);

impl Project {
    pub fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fastdata_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Deref for Project {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Project {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// In-memory database already migrated to `models`.
pub fn database(tag: &str, models: &[Table]) -> Database {
    let project = Project::new(tag);
    Database::make_migrations(models, &project).unwrap();
    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&project).unwrap();
    db
}
