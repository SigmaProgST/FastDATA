//! End-to-end test of the high-level API, through the configured connection.
use fastdata::{Database, Model, set};

#[derive(Debug, Clone, Default, PartialEq, Model)]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    nombre: String,
    rol: Option<String>,
    edad: i32,
    activo: bool,
}

// A single test: FASTDATA_CONFIG is process-wide.
#[test]
fn orm_crud() -> fastdata::Result<()> {
    let dir = std::env::temp_dir().join(format!("fastdata_orm_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    let config = dir.join("fastdata.toml");
    std::fs::write(
        &config,
        format!(
            "[database]\npath_database = \"{}\"\n",
            dir.join("app.db").display()
        ),
    )?;
    // SAFETY: this test binary has one test and no other threads read the environment.
    unsafe { std::env::set_var("FASTDATA_CONFIG", &config) };
    fastdata::make_migrations!(in &dir; User)?;
    Database::connect()?.migrate(&dir)?;

    let juan = User::create(User {
        nombre: "Juan".into(),
        edad: 25,
        activo: true,
        ..Default::default()
    })?;
    assert!(juan.id > 0);
    let ana =
        User::insert(set! { "nombre" => "Ana", "rol" => "admin", "edad" => 17, "activo" => true })?;
    User::insert(set! { "nombre" => "100%", "edad" => 40, "activo" => false })?;

    assert_eq!(User::all()?.len(), 3);
    assert_eq!(User::nombre("Juan").first()?, Some(juan.clone()));
    assert_eq!(User::nombre("Juan").AND(User::edad__gt(18)).all()?.len(), 1);
    assert_eq!(
        User::activo(true)
            .AND(User::edad__gte(18).OR(User::rol("admin")))
            .all()?
            .len(),
        2
    );
    assert_eq!(
        User::edad__gte(18).order_by_desc("edad").limit(1).all()?[0].edad,
        40
    );
    assert_eq!(
        User::edad__between(17, 25).order_by_asc("nombre").all()?,
        vec![ana.clone(), juan.clone()]
    );
    assert_eq!(User::order_by_asc("edad").first()?, Some(ana.clone()));
    assert_eq!(User::nombre__contains("%").all()?.len(), 1);
    assert_eq!(User::rol(None::<String>).all()?.len(), 2);
    assert!(User::nombre__is_in(["Ana", "Juan"]).all()?.len() == 2);

    // Writes must not silently ignore order or limit.
    assert!(User::activo(true).limit(1).delete().is_err());
    assert!(
        User::activo(true)
            .AND(User::edad(1).limit(1))
            .all()
            .is_err()
    );
    assert_eq!(User::all()?.len(), 3);

    assert_eq!(
        User::id(juan.id).update(set! { "nombre" => "Juan David", "edad" => 26 })?,
        1
    );
    assert_eq!(User::id(juan.id).first()?.map(|u| u.edad), Some(26));
    assert_eq!(User::activo(false).delete()?, 1);
    assert_eq!(User::id(ana.id).delete()?, 1);
    assert_eq!(User::all()?.len(), 1);

    // The reused connection must notice that the database file was replaced.
    std::fs::remove_file(dir.join("app.db"))?;
    Database::connect()?.migrate(&dir)?;
    assert!(User::all()?.is_empty());

    std::fs::remove_dir_all(dir)?;
    Ok(())
}
