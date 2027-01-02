//! Integrity guarantees of the migration history.
mod common;

use common::Project;
use fastdata::{Database, Model, make_migrations, migrate::verify};
use std::{fs, path::Path};

#[derive(Model)]
#[table_name = "notes"]
#[allow(dead_code)]
struct Note {
    #[pk]
    id: i64,
    body: String,
}

mod v2 {
    #[derive(fastdata::Model)]
    #[table_name = "notes"]
    #[allow(dead_code)]
    pub struct Note {
        #[pk]
        id: i64,
        body: String,
        tag: Option<String>,
    }
}

fn project(tag: &str) -> Project {
    let project = Project::new(tag);
    make_migrations!(in &project; Note).unwrap();
    make_migrations!(in &project; v2::Note).unwrap();
    project
}

fn edit(file: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(file).unwrap();
    assert!(text.contains(from), "{from} not found in {text}");
    fs::write(file, text.replace(from, to)).unwrap();
}

fn failure(project: &Project) -> String {
    verify(project).unwrap_err().to_string()
}

#[test]
fn an_untouched_history_is_sealed() {
    let project = project("sealed");
    assert_eq!(verify(&project).unwrap().sealed, 2);
}

#[test]
fn edited_sql_is_rejected_before_running() {
    let project = project("sql");
    edit(
        &project.join("migrations/0002.sql"),
        "ADD COLUMN",
        "ADD  COLUMN",
    );
    assert!(failure(&project).contains(".sql fue modificado"));
    let mut db = Database::open_in_memory().unwrap();
    assert!(db.migrate(&project).is_err());
}

#[test]
fn edited_snapshot_is_rejected() {
    let project = project("snapshot");
    edit(&project.join("snapshots/0002.json"), "\"tag\"", "\"gat\"");
    assert!(failure(&project).contains("sello"));
}

#[test]
fn a_missing_link_is_rejected() {
    let project = project("gap");
    fs::remove_file(project.join("snapshots/0001.json")).unwrap();
    assert!(failure(&project).contains("numeración"));
}

#[test]
fn windows_line_endings_are_not_tampering() {
    let project = project("crlf");
    for file in ["migrations/0001.sql", "snapshots/0001.json"] {
        edit(&project.join(file), "\n", "\r\n");
    }
    assert!(verify(&project).is_ok());
}

#[test]
fn an_applied_migration_cannot_change() {
    let project = Project::new("applied");
    // Handwritten migrations have no snapshot; the database remembers them.
    fs::create_dir_all(project.join("migrations")).unwrap();
    let file = project.join("migrations/0001.sql");
    fs::write(&file, "CREATE TABLE a (x);").unwrap();
    let mut db = Database::open_in_memory().unwrap();
    assert_eq!(db.migrate(&project).unwrap(), ["0001.sql"]);
    assert!(db.migrate(&project).unwrap().is_empty());
    fs::write(&file, "CREATE TABLE b (x);").unwrap();
    let error = db.migrate(&project).unwrap_err().to_string();
    assert!(error.contains("después de haberse aplicado"));
}

#[test]
fn snapshots_from_earlier_versions_still_work() {
    let project = Project::new("legacy");
    fs::create_dir_all(project.join("migrations")).unwrap();
    fs::create_dir_all(project.join("snapshots")).unwrap();
    fs::write(project.join("migrations/0001.sql"), "SELECT 1;").unwrap();
    fs::write(project.join("snapshots/0001.json"), "[]").unwrap();
    make_migrations!(in &project; Note).unwrap();
    let integrity = verify(&project).unwrap();
    assert_eq!((integrity.legacy, integrity.sealed), (1, 1));
    // The first seal also protects the legacy file before it.
    fs::write(project.join("snapshots/0001.json"), "[ ]").unwrap();
    assert!(failure(&project).contains("cadena"));
}

#[test]
fn concurrent_generation_and_reserved_names_are_refused() {
    let project = Project::new("lock");
    fs::create_dir_all(project.join("snapshots")).unwrap();
    fs::write(project.join("snapshots/.lock"), "").unwrap();
    assert!(make_migrations!(in &project; Note).is_err());
    assert!(Database::make_migrations(&[Note::schema(), Note::schema()], &project).is_err());
}
