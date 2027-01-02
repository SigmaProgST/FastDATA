//! Committed writes of the static API survive an abrupt death, and reach the `.db`
//! file on their own when the writes pause or the process exits.
use fastdata::{Database, Model, set};
use std::{path::Path, process::Command, time::Duration};

#[derive(Model)]
#[allow(dead_code)]
struct Item {
    #[pk]
    id: i64,
    name: String,
}

/// Rows seen by a tool that reads a copy of the `.db` file (and optionally its WAL).
fn rows(dir: &Path, with_wal: bool) -> i64 {
    let copy = dir.join(if with_wal { "full.db" } else { "alone.db" });
    std::fs::copy(dir.join("app.db"), &copy).unwrap();
    if with_wal && dir.join("app.db-wal").exists() {
        std::fs::copy(dir.join("app.db-wal"), dir.join("full.db-wal")).unwrap();
    }
    rusqlite::Connection::open(&copy)
        .unwrap()
        .query_row("SELECT COUNT(*) FROM item", [], |r| r.get(0))
        .unwrap()
}

#[test]
fn committed_writes_are_never_lost_and_reach_the_main_file() {
    if let Ok(mode) = std::env::var("FASTDATA_CHILD") {
        let id: i64 = if mode == "abort" { 1 } else { 2 };
        Item::insert(set! { "id" => id, "name" => "a" }).unwrap();
        if mode == "abort" {
            std::process::abort(); // like Ctrl+C or a crash: nothing else runs
        }
        std::process::exit(0); // exits before the pause elapses
    }
    let dir = std::env::temp_dir().join(format!("fastdata_persist_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("fastdata.toml");
    std::fs::write(
        &config,
        format!(
            "[database]\npath_database = \"{}\"\n",
            dir.join("app.db").display()
        ),
    )
    .unwrap();
    // SAFETY: this test binary has one test and no other threads read the environment.
    unsafe { std::env::set_var("FASTDATA_CONFIG", &config) };
    fastdata::make_migrations!(in &dir; Item).unwrap();
    Database::connect().unwrap().migrate(&dir).unwrap();

    let child = |mode: &str| {
        Command::new(std::env::current_exe().unwrap())
            .env("FASTDATA_CHILD", mode)
            .status()
            .unwrap()
    };
    // Killed right after the commit: the row is safe in the WAL.
    assert!(!child("abort").success());
    assert_eq!(rows(&dir, true), 1);
    // A normal exit copies everything into the main file.
    assert!(child("exit").success());
    assert_eq!(rows(&dir, false), 2);
    // And so does a pause, while the process keeps running.
    Item::insert(set! { "id" => 3, "name" => "c" }).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(rows(&dir, false), 3);
    std::fs::remove_dir_all(dir).unwrap();
}
