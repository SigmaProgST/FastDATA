use fastdata::{Model, Q};
#[derive(Model)]
#[table_name = "users"]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    nombre: String,
    apellido: String,
    edad: u32,
}
#[allow(dead_code)]
fn ergonomic_api_examples() -> fastdata::Result<()> {
    let _q = User::query((Q::eq("nombre", "Juan"), Q::gte("edad", 18)))
        .sort_by_desc("id")
        .limit(10);
    let _field = User::nombre__eq("Juan").sort_by_desc("id");
    let _delete = User::delete(Q::eq("nombre", "Juan"));
    let _update = User::nombre__eq("Juan").update((("apellido", "Duque"),));
    let _delete_chain = User::apellido__eq("Duque").delete();
    let _insert = User::insert((("nombre", "Juan"), ("apellido", "Duque"), ("edad", 18u32)));
    Ok(())
}
