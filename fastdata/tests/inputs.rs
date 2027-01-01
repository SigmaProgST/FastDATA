use std::collections::{BTreeMap, HashMap};

use fastdata::{Database, Filter, Model, Value};

#[derive(Debug, PartialEq, Model)]
struct Person {
    #[pk]
    #[autoincrement]
    id: i64,
    name: String,
    age: i32,
}

#[derive(Debug, PartialEq, Model)]
struct Tag {
    #[pk]
    #[autoincrement]
    id: i64,
    label: String,
}

fn database(tag: &str) -> (Database, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("fastdata_inputs_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    fastdata::make_migrations!(in &dir; Person, Tag).unwrap();

    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&dir).unwrap();
    (db, dir)
}

#[test]
fn create_accepts_tuple_list_and_dictionaries() {
    let (mut db, dir) = database("create");
    let mut people = db.model::<Person>();

    // A tuple of named values, with each value retaining its Rust type.
    let ana = people.create((("name", "Ana"), ("age", 30))).unwrap();

    // A list can mix value types by storing them as Value.
    let values = vec![
        ("name", Value::from("Luis")),
        ("age", Value::from(19)),
    ];
    let luis = people.create(values).unwrap();

    // A HashMap with borrowed string keys.
    let values = HashMap::from([
        ("name", Value::from("Marta")),
        ("age", Value::from(25)),
    ]);
    let marta = people.create(values).unwrap();

    // A borrowed map with owned String keys is also accepted.
    let values = HashMap::from([
        (String::from("name"), Value::from("Eva")),
        (String::from("age"), Value::from(22)),
    ]);
    let eva = people.create(&values).unwrap();

    // BTreeMap is supported too.
    let values = BTreeMap::from([
        ("name", Value::from("Noe")),
        ("age", Value::from(28)),
    ]);
    let noe = people.create(values).unwrap();

    assert_eq!(people.filter(("id", ana)).first_typed().unwrap().unwrap().name, "Ana");
    assert_eq!(people.filter(("id", luis)).first_typed().unwrap().unwrap().name, "Luis");
    assert_eq!(people.filter(("id", marta)).first_typed().unwrap().unwrap().name, "Marta");
    assert_eq!(people.filter(("id", eva)).first_typed().unwrap().unwrap().name, "Eva");
    assert_eq!(people.filter(("id", noe)).first_typed().unwrap().unwrap().name, "Noe");
    assert_eq!(people.all_typed().unwrap().len(), 5);

    drop(people);
    assert!(db.model::<Tag>().all_typed().unwrap().is_empty());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn update_accepts_tuple_list_and_dictionary() {
    let (mut db, dir) = database("update");
    let mut people = db.model::<Person>();
    let id = people.create((("name", "Ana"), ("age", 30))).unwrap();

    people
        .filter(Filter::eq("id", id))
        .update((("name", "Ana María"), ("age", 31)))
        .unwrap();

    let values = vec![("age", Value::from(32))];
    people.filter(("id", id)).update(values).unwrap();

    let values = HashMap::from([("age", Value::from(33))]);
    people.filter(("id", id)).update(values).unwrap();

    let found = people.filter(("id", id)).first_typed().unwrap().unwrap();
    assert_eq!(found.name, "Ana María");
    assert_eq!(found.age, 33);

    let adults = people
        .filter(Filter::gt("age", 18).and(Filter::lt("age", 40)))
        .all_typed()
        .unwrap();
    assert_eq!(adults.len(), 1);

    drop(people);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
