use orm_core::{fields, migrate::make_migrations, models, CascadeError, Database, Filter, Model, Query, Value};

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
    let dir = std::env::temp_dir().join(format!("fd_qs_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    make_migrations(&models![User], &dir).unwrap();
    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    db
}

fn user(name: &str) -> User {
    User { id: 0, name: name.into(), score: None, active: true, photo: Some(vec![1]), extra: None }
}

#[test]
fn save_filter_and_typed_roundtrip() {
    let mut db = base("save");
    let mut users = db.model::<User>();
    let id = users.save(&user("ana")).unwrap();
    let mut ana = users.filter(Filter::eq("id", id)).first_typed().unwrap().unwrap();
    assert_eq!(ana, User { id, ..user("ana") });
    ana.score = Some(4.5);
    assert_eq!(users.save(&ana).unwrap(), id);
    assert_eq!(users.all_typed().unwrap(), vec![ana]);
    assert!(users.filter(Filter::eq("nope", 1)).all().is_err());
    assert_eq!(users.filter(Filter::All).delete().unwrap(), 1);
    assert!(users.all().unwrap().is_empty());
}

#[test]
fn cascade_rolls_back_and_names_the_step() {
    let mut db = base("cascade");
    let insert = || Query::insert::<User>(fields!(name = "a", active = true));
    let error = db.cascade([insert(), insert()]).unwrap_err();
    assert_eq!(error.downcast_ref::<CascadeError>().unwrap().step, 2);
    assert!(db.model::<User>().all().unwrap().is_empty());

    // dentro de una transacción: se deshace la cascada, no lo anterior
    db.transaction(|tx| {
        tx.model::<User>().save(&user("b"))?;
        assert!(tx.cascade([insert(), insert()]).is_err());
        Ok(())
    })
    .unwrap();
    assert_eq!(db.model::<User>().all().unwrap().len(), 1);
}
