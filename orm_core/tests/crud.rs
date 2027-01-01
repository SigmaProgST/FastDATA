use orm_core::{migrate::make_migrations, models, Database, Filter, Model, Value};

#[derive(Model)]
#[allow(dead_code)]
struct Item {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    nombre: String,
    activo: bool,
    precio: Option<f64>,
    foto: Option<Vec<u8>>,
    extra: Option<Value>,
}

fn base(nombre: &str) -> Database {
    let dir = std::env::temp_dir().join(format!("fd_{nombre}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    make_migrations(&models![Item], &dir).unwrap();
    let mut db = Database::open_in_memory().unwrap();
    db.migrate(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    db
}

fn item(nombre: &str) -> [(&str, Value); 2] {
    [("nombre", nombre.into()), ("activo", true.into())]
}

#[test]
fn crud_con_todos_los_tipos() {
    let mut db = base("crud");
    let id = db.insert::<Item>(&[
        ("nombre", "a'; DROP TABLE item; --".into()),
        ("activo", true.into()),
        ("precio", 2.5.into()),
        ("foto", vec![1u8, 2].into()),
        ("extra", "libre".into()),
    ]).unwrap();
    assert_eq!(db.select::<Item>(Filter::eq("id", id)).unwrap()[0][4], Value::Blob(vec![1, 2]));
    assert_eq!(db.update::<Item>(&[("precio", Value::Null)], Filter::eq("id", id)).unwrap(), 1);
    assert_eq!(db.select::<Item>(Filter::eq("precio", Value::Null)).unwrap().len(), 1);
    assert_eq!(db.delete::<Item>(Filter::eq("id", id)).unwrap(), 1);
}

#[test]
fn una_transaccion_fallida_no_deja_rastro() {
    let mut db = base("tx");
    let result = db.transaction(|tx| {
        tx.insert::<Item>(&item("a"))?;
        tx.insert::<Item>(&item("a")) // viola unique
    });
    assert!(result.is_err());
    assert!(db.select::<Item>(Filter::All).unwrap().is_empty());
    assert!(db.delete::<Item>(Filter::eq("no_existe", 1)).is_err());
}
