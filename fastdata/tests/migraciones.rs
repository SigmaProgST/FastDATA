use fastdata::migrate::migrate;
use rusqlite::Connection;

mod v1 {
    #[derive(fastdata::Model)]
    #[table_name = "users"]
    #[allow(dead_code)]
    pub struct User {
        #[pk]
        #[autoincrement]
        id: i64,
        name: String,
    }
}
mod v2 {
    #[derive(fastdata::Model)]
    #[table_name = "users"]
    #[allow(dead_code)]
    pub struct User {
        #[pk]
        #[autoincrement]
        id: i64,
        name: Option<String>,
        age: Option<i32>,
    }
}

#[test]
fn crea_modifica_y_conserva_los_datos() {
    let dir = std::env::temp_dir().join(format!("fastdata_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut db = Connection::open_in_memory().unwrap();

    fastdata::make_migrations!(in &dir; v1::User).unwrap();
    assert_eq!(migrate(&mut db, &dir).unwrap(), ["0001.sql"]);
    db.execute("INSERT INTO users (name) VALUES ('Ana')", [])
        .unwrap();

    fastdata::make_migrations!(in &dir; v2::User).unwrap();
    assert_eq!(migrate(&mut db, &dir).unwrap(), ["0002.sql"]);
    let name: String = db
        .query_row("SELECT name FROM users", [], |r| r.get(0))
        .unwrap();
    assert_eq!(name, "Ana");

    assert!(
        fastdata::make_migrations!(in &dir; v2::User)
            .unwrap()
            .is_none()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
