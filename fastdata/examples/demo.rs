//! CRUD demo using only the high-level API.
//!
//! Run it with `cargo run --example demo`, from this crate or from the workspace root.
use fastdata::prelude::*;

#[derive(Debug, Default, Model)]
#[table_name = "users"]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    nombre: String,
    apellido: String,
    email: Option<String>,
    rol: Option<String>,
    edad: i32,
    activo: bool,
    test: bool,
}

fn main() -> fastdata::Result<()> {
    make_migrations!(User)?;
    let mut db = Database::connect()?;
    migrate!(db)?;
    drop(db);

    // Keeps the demo repeatable.
    User::id__is_not_null().delete()?;

    let juan = User::create(User {
        nombre: "Juan".into(),
        apellido: "Duque".into(),
        edad: 25,
        activo: true,
        ..Default::default()
    })?;
    User::insert(set! {
        "nombre" => "Ana",
        "apellido" => "Riveros",
        "email" => "ana@gmail.com",
        "rol" => "admin",
        "edad" => 17,
        "activo" => true,
        "test" => false,
    })?;

    println!("Todos: {:#?}", User::all()?);
    println!("Juan: {:?}", User::nombre("Juan").first()?);
    println!(
        "Adultos Juan: {:?}",
        User::nombre("Juan").AND(User::edad__gt(18)).all()?
    );
    println!(
        "Anidada: {:?}",
        User::activo(true)
            .AND(User::edad__gte(18).OR(User::rol("admin")))
            .all()?
    );
    println!(
        "Top 10: {:?}",
        User::edad__gte(18).order_by_desc("edad").limit(10).all()?
    );
    println!(
        "Rango: {:?}",
        User::edad__between(18, 30).order_by_asc("nombre").all()?
    );
    println!(
        "Texto: {:?}",
        User::nombre__contains("Juan")
            .OR(User::email__like("%@gmail.com"))
            .all()?
    );

    // Each write is read back to show what is stored.
    let changed = User::id(juan.id).update(set! { "nombre" => "Juan David", "edad" => 26 })?;
    println!("Editados: {changed} -> {:?}", User::id(juan.id).first()?);

    let removed = User::nombre("Ana").delete()?;
    println!("Eliminados: {removed}");
    println!("Quedan en la base: {:#?}", User::all()?);
    Ok(())
}
