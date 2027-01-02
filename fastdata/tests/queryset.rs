mod common;

use fastdata::{Database, Filter, Model, Value};

#[derive(Debug, PartialEq, Model)]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    name: String,
    score: Option<f64>,
    active: bool,
    photo: Option<Vec<u8>>,
    extra: Option<Value>,
}

fn base(tag: &str) -> Database {
    common::database(tag, &[User::schema()])
}

fn user(name: &str) -> User {
    User {
        id: 0,
        name: name.into(),
        score: None,
        active: true,
        photo: Some(vec![1]),
        extra: None,
    }
}

#[test]
fn save_filter_and_typed_roundtrip() {
    let mut db = base("save");
    let mut users = db.model::<User>();
    let id = users.save(&user("ana")).unwrap();
    let mut ana = users
        .filter(Filter::eq("id", id))
        .first_typed()
        .unwrap()
        .unwrap();
    assert_eq!(ana, User { id, ..user("ana") });
    ana.score = Some(4.5);
    assert_eq!(users.save(&ana).unwrap(), id);
    assert_eq!(users.all_typed().unwrap(), vec![ana]);
    assert!(users.filter(Filter::eq("nope", 1)).all().is_err());
    assert_eq!(users.filter(Filter::All).delete().unwrap(), 1);
    assert!(users.all().unwrap().is_empty());
}

#[test]
fn a_failed_batch_rolls_back_completely() {
    let mut db = base("batch");
    let result = db.transaction(|tx| {
        tx.model::<User>().save(&user("a"))?;
        tx.insert::<User>((("name", "a"), ("active", true))) // violates unique
    });
    assert!(result.is_err());
    assert!(db.model::<User>().all().unwrap().is_empty());
}
