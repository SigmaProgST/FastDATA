# FastDATA
### Versión 0.1.1
[English](README.md) | **Español**

Genera migraciones para SQLite a partir de structs en Rust y permite trabajar con los datos mediante un ORM pequeño y tipado, inspirado en los principios de diseño de Django 🐍.

## Principio de diseño 📐

Practicidad y seguridad al escribir y mantener código Rust para modelar, migrar y consultar bases de datos SQLite 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## Qué hace ✅

* Define tablas en Rust con `#[derive(Model)]`.
* Detecta cambios en el esquema y genera los archivos `.sql` y `.json` correspondientes.
* Guarda snapshots de las migraciones en la carpeta `snapshots/` de la aplicación.
* Aplica las migraciones pendientes a una base de datos SQLite.
* Inserta, consulta, actualiza y elimina datos mediante los modelos.
* Convierte resultados de consultas en structs tipados de Rust o devuelve valores sin tipar.
* Agrupa operaciones en transacciones y cascadas atómicas: todos los cambios se confirman juntos o se revierten.
* Acepta valores de columnas mediante tuplas, arreglos, vectores, `HashMap` o `BTreeMap`. No es necesario utilizar una macro `fields!`.

## Requisitos 🧰

* Rust 1.85 o superior.
* Un compilador de C (SQLite se compila con el proyecto mediante la característica `bundled` de `rusqlite`).

## Instalación 📦

Agrega FastDATA a tu `Cargo.toml`:

```toml
[dependencies]
fastdata = { git = "https://github.com/SigmaProgST/FastDATA", tag = "v0.1.1" }
```

## Inicio rápido 🚀

El siguiente código va en `src/main.rs` de tu aplicación:

```rust
use fastdata::prelude::*;

#[derive(Debug, Model)]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    email: String,
    name: String,
    age: i32,
    active: bool,
}

fn main() -> fastdata::Result<()> {
    // Pasa directamente los tipos de los modelos. No necesitas models![User].
    make_migrations!(User)?;

    let mut db = Database::open("app.db")?;
    migrate!(db)?;

    let mut users = db.model::<User>();
    let ana_id = users.create((
        ("email", "ana@example.com"),
        ("name", "Ana"),
        ("age", 30),
        ("active", true),
    ))?;

    let ana = users.filter(("id", ana_id)).first_typed()?;
    println!("{ana:?}");
    Ok(())
}
```

Para varios modelos, pasa sus tipos a la misma macro:

```rust
make_migrations!(User, Post, Comment)?;
```

Para elegir explícitamente el directorio del proyecto:

```rust
make_migrations!(in "./mi_app"; User, Post)?;
db.migrate("./mi_app")?;
```

La macro delega la preparación del esquema a `Database::make_migrations`; internamente recopila el esquema de cada modelo. `models!` sigue disponible como ayuda de compatibilidad, pero no es necesaria en el flujo habitual.

## Ejemplos CRUD 🧩

Estos ejemplos asumen que `users` es un manejador de tabla creado con `db.model::<User>()`.

### Insertar: tupla, lista o diccionario

```rust
use std::collections::{BTreeMap, HashMap};
use fastdata::Value;

// Una tupla de pares (columna, valor). Cada valor conserva su tipo de Rust.
let ana = users.create((
    ("email", "ana@example.com"),
    ("name", "Ana"),
    ("age", 30),
    ("active", true),
))?;

// Un Vec puede contener tipos distintos si los convertimos a Value.
let values = vec![
    ("email", Value::from("luis@example.com")),
    ("name", Value::from("Luis")),
    ("age", Value::from(19)),
    ("active", Value::from(true)),
];
let luis = users.create(values)?;

// HashMap con claves de texto prestadas.
let values = HashMap::from([
    ("email", Value::from("maria@example.com")),
    ("name", Value::from("María")),
    ("age", Value::from(27)),
    ("active", Value::from(true)),
]);
let maria = users.create(values)?;

// HashMap con claves String propias: se puede pasar por referencia.
let values = HashMap::from([
    (String::from("email"), Value::from("eva@example.com")),
    (String::from("name"), Value::from("Eva")),
    (String::from("age"), Value::from(22)),
    (String::from("active"), Value::from(true)),
]);
let eva = users.create(&values)?;

// También se admite BTreeMap.
let values = BTreeMap::from([
    ("email", Value::from("noe@example.com")),
    ("name", Value::from("Noé")),
    ("age", Value::from(28)),
    ("active", Value::from(true)),
]);
let noe = users.create(values)?;
```

Para una colección que contiene distintos tipos de valores, utiliza `Value::from(...)`, como en los ejemplos de listas y diccionarios. Los arreglos y vectores cuyos valores comparten un mismo tipo de Rust se pueden pasar sin convertirlos explícitamente a `Value`.

### Guardar una instancia del modelo

`save` inserta cuando la llave autoincremental vale `0` y actualiza cuando la llave primaria ya existe:

```rust
let mut ana = User {
    id: 0,
    email: "ana@example.com".into(),
    name: "Ana".into(),
    age: 30,
    active: true,
};
let ana_id = users.save(&ana)?;

ana.age = 31;
users.save(&ana)?;
```

### Consultar

```rust
// Todas las filas, decodificadas como structs User.
let everyone: Vec<User> = users.all_typed()?;

// Filas sin tipar, como Vec<Value>.
let raw_rows = users.all()?;

// Igualdad y comparaciones.
let ana = users.filter(Filter::eq("id", ana_id)).first_typed()?;
let adults = users.filter(Filter::gt("age", 17)).all_typed()?;
let minors = users.filter(Filter::lt("age", 18)).all_typed()?;

// Combinar condiciones con AND / OR.
let active_adults = users
    .filter(Filter::gt("age", 17).and(Filter::eq("active", true)))
    .all_typed()?;
```

`first()` y `first_typed()` devuelven como máximo una fila coincidente, ordenada por llave primaria.

### Actualizar

```rust
// Una tupla de pares columna/valor.
users.filter(("id", ana_id)).update((("age", 32), ("name", "Ana D.")))?;

// Un vector de valores.
users.filter(("id", ana_id)).update(vec![("age", 33)])?;

// Un diccionario de valores.
let patch = HashMap::from([("age", Value::from(34))]);
users.filter(("id", ana_id)).update(patch)?;
```

### Eliminar

```rust
users.filter(("id", ana_id)).delete()?;
```

## Transacciones y cascadas 🔒

Una transacción confirma todas sus operaciones juntas. Si alguna devuelve un error, la transacción se revierte:

```rust
db.transaction(|tx| {
    let mut users = tx.model::<User>();
    let eva = users.create((("email", "eva@example.com"), ("name", "Eva"), ("age", 22), ("active", true)))?;
    users.filter(("id", eva)).update(("age", 23))?;
    users.filter(("id", ana_id)).delete()?;
    Ok(())
})?;
```

Una cascada agrupa operaciones de uno o varios modelos y las ejecuta en una sola transacción:

```rust
db.cascade([
    Query::insert::<User>((("email", "sara@example.com"), ("name", "Sara"), ("age", 40), ("active", true))),
    Query::update::<User>(("age", 41), Filter::eq("name", "Sara")),
    Query::delete::<User>(Filter::lt("age", 18)),
    Query::select::<User>(Filter::eq("active", true)),
])?;
```

## Atributos y tipos soportados 🧱

| Atributo | Efecto |
|---|---|
| `#[table_name = "..."]` | Sobrescribe el nombre de la tabla. |
| `#[pk]` | Marca la llave primaria (una por modelo). |
| `#[unique]` | Agrega una restricción de unicidad. |
| `#[autoincrement]` | Requiere `#[pk]` y una columna entera. |

| Tipo de campo en Rust | Tipo en SQLite |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` | `INTEGER` |
| `bool` | `INTEGER` |
| `f32`, `f64` | `REAL` |
| `String` | `TEXT` |
| `Vec<u8>` | `BLOB` |
| `Value` | `ANY` |
| `Option<T>` | Permite `NULL` para un tipo `T` soportado. |

## Qué NO hace ❌

* Preservar automáticamente los datos al renombrar una tabla o columna. Por ahora, un renombre se interpreta como eliminar el objeto anterior y crear uno nuevo.
* Soportar relaciones mediante llaves foráneas, índices personalizados o triggers.
* Conservar cambios manuales del esquema cuando una migración reconstruye una tabla.
* Ofrecer `order_by`, `limit` arbitrario o un conjunto amplio de operadores SQL todavía.

## Hoja de ruta 🎯

### Corto plazo

* Valores por defecto en columnas.
* Renombres explícitos sin pérdida de datos.
* Llaves foráneas, índices y triggers.
* Comandos CLI para `makemigrations` y `migrate`.

### Mediano plazo

* `order_by`, `limit` y filtros adicionales.
* Relaciones entre modelos.
* Inspección de esquemas de bases de datos existentes.

### Largo plazo

* Herramientas CLI para administrar aplicaciones web e integración con APIs externas.

## Demo y desarrollo 🛠️

La demo independiente es `demo.rs`, ubicada en la raíz del repositorio y fuera de ambos crates de biblioteca (`fastdata/` y `fastdata_macros/`). Incluye creación de modelos, conexión a SQLite en archivo, migraciones, entradas con tuplas/listas/diccionarios, consultas tipadas y sin tipar, actualizaciones, transacciones y cascadas.

Ejecuta la demo desde la raíz del repositorio:

```bash
cargo run --bin demo
```

Ejecuta las pruebas:

```bash
cargo test --workspace
```

## Licencia 📄

Consulta el archivo [LICENSE](LICENSE).
