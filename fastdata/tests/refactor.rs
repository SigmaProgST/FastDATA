use fastdata::{Column, ColumnType, Database, Model, Q, Table, Value};

#[derive(Model)]
struct Person {
    #[pk]
    #[autoincrement]
    id: i64,
    name: String,
    age: i64,
}

#[derive(Model)]
struct Counter {
    #[pk]
    value: u64,
}

#[test]
fn q_operators_and_multiple_atomic_filters() {
    let dir = std::env::temp_dir().join(format!("fastdata_q_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    fastdata::make_migrations!(in &dir; Person).unwrap();
    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&dir).unwrap();
    db.insert::<Person>((("name", "Juan"), ("age", 30_i64))).unwrap();
    db.insert::<Person>((("name", "Ana"), ("age", 20_i64))).unwrap();
    let rows = db.select::<Person>((Q::gte("age", 20), Q::lt("age", 31))).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(db.select::<Person>(Q::contains("name", "ua")).unwrap().len(), 1);
    assert_eq!(db.select::<Person>(Q::is_in("name", ["Juan", "Ana"])).unwrap().len(), 2);
    assert_eq!(db.select::<Person>(Q::not_in("name", Vec::<&str>::new())).unwrap().len(), 2);
    assert_eq!(db.select::<Person>(Q::is_null("name")).unwrap().len(), 0);
    assert_eq!(db.select::<Person>(Q::is_not_null("name")).unwrap().len(), 2);
    assert_eq!(db.select::<Person>(Q::eq("name", "Juan") | Q::eq("name", "Ana")).unwrap().len(), 2);
    assert_eq!(db.select::<Person>(Q::ne("name", "Juan")).unwrap().len(), 1);
    assert_eq!(db.select::<Person>(Q::like("name", "J%")).unwrap().len(), 1);
    assert_eq!(db.select::<Person>(Q::gt("age", 20) & Q::lte("age", 30)).unwrap().len(), 1);
    assert_eq!(db.select::<Person>(Q::not_in("age", [20_i64])).unwrap().len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unsigned_overflow_is_an_error_not_a_truncation() {
    let dir = std::env::temp_dir().join(format!("fastdata_unsigned_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    fastdata::make_migrations!(in &dir; Counter).unwrap();
    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&dir).unwrap();
    assert!(db.insert::<Counter>(("value", u64::MAX)).is_err());
    std::fs::remove_dir_all(dir).unwrap();
    assert!(matches!(Value::from(u64::MAX), Value::UInt(u64::MAX)));
}

#[test]
fn comparator_detects_table_rename() {
    let col = Column { name: "id".into(), col_type: ColumnType::Int, is_pk: true,
        is_nullable: false, is_unique: false, autoincrement: true };
    let old = Table { name: "old_users".into(), columns: vec![col.clone()] };
    let new = Table { name: "users".into(), columns: vec![col] };
    let ops = fastdata::comparator::diff(&[old.clone()], &[new.clone()]);
    assert!(matches!(&ops[0], fastdata::comparator::SchemaOperation::RenameTable { from, to }
        if from == "old_users" && to == "users"));
    assert_eq!(fastdata::sqlite::plan(&[old], &[new]), vec!["ALTER TABLE \"old_users\" RENAME TO \"users\";"]);
}
