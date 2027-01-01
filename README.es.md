# FastDATA
### Versión 0.1.1
[English](README.md) | **Español**

Genera migraciones a SQLite a partir de structs en Rust, inspirado en los principios de diseño de Django 🐍.

## Principio de diseño 📐
Practicidad y seguridad al escribir y mantener código Rust para modelar y evolucionar bases de datos en SQLite 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## Qué hace ✅
* Define tablas en código Rust con la macro `#[derive(Model)]`.
* Detecta cambios y genera los archivos `.sql` y `.json` correspondientes.
* Guarda los cambios de cada migración en una carpeta `snapshots` dentro de tu proyecto.
* Aplica las migraciones pendientes.
* Inserta, consulta, actualiza y elimina datos desde los modelos.
* Agrupa operaciones en transacciones y cascadas: todo o nada.

## Requisitos 🧰
* Rust 1.85 o superior.
* Un compilador de C (SQLite se compila con el proyecto).

## Instalación 📦
```toml
[dependencies]
orm_core = { git = "https://github.com/SigmaProgST/FastDATA", tag = "v0.1.1" }
```

## Casos de uso 🚀
Los fragmentos van dentro de `fn main() -> orm_core::Result<()>`.

### Modelo y preparación
```rust
use orm_core::{fields, make_migrations, migrate, models, Database, Filter, Model, Query};

#[derive(Debug, Model)]
struct User {
    #[pk]
    #[autoincrement]
    id: i64,
    name: String,
    age: i32,
}

make_migrations!(&models![User])?;
let mut db = Database::open("app.db")?;
migrate!(db)?;

let mut users = db.model::<User>();
```

### Insertar
```rust
// A partir de campos
let ana = users.create(fields!(name = "Ana", age = 30))?;

// A partir de una instancia (id = 0 significa nueva)
let luis = users.save(&User { id: 0, name: "Luis".into(), age: 15 })?;
```

### Consultar
```rust
// Todos
let everyone = users.all_typed()?;

// Filtrados
let adults = users.filter(Filter::gt("age", 17)).all_typed()?;

// El primero que coincida
let found = users.filter(Filter::eq("id", ana)).first_typed()?;
```

### Actualizar
```rust
// Todas las filas que cumplan el filtro
users.filter(Filter::eq("id", ana)).update(fields!(age = 31))?;

// Una instancia ya guardada
if let Some(mut user) = users.filter(Filter::eq("id", luis)).first_typed()? {
    user.age = 16;
    users.save(&user)?;
}
```

### Eliminar
```rust
users.filter(Filter::eq("id", luis)).delete()?;
```

### Transacción
Todo se confirma junto; si algo falla, se revierte.

```rust
db.transaction(|tx| {
    let mut users = tx.model::<User>();
    let eva = users.create(fields!(name = "Eva", age = 22))?;
    users.filter(Filter::eq("id", eva)).update(fields!(age = 23))?;
    users.filter(Filter::eq("id", ana)).delete()?;
    Ok(())
})?;
```

### Cascada
Una lista de operaciones, de uno o varios modelos, en una sola transacción.

```rust
db.cascade([
    Query::insert::<User>(fields!(name = "Sara", age = 40)),
    Query::update::<User>(fields!(age = 41), Filter::eq("name", "Sara")),
    Query::delete::<User>(Filter::lt("age", 18)),
])?;
```

## Atributos y tipos 🧩
| Atributo | Efecto |
|---|---|
| `#[table_name = "..."]` | Cambia el nombre de la tabla |
| `#[pk]` | Llave primaria (solo una) |
| `#[unique]` | Valor único |
| `#[autoincrement]` | Requiere `#[pk]` y un entero |

| Rust | SQLite |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `bool` | `INTEGER` |
| `f32`, `f64` | `REAL` |
| `String` | `TEXT` |
| `Vec<u8>` | `BLOB` |
| `Value` | `ANY` |
| `Option<T>` | Permite `NULL` |

## Qué NO hace ❌
* Preservar datos al renombrar: renombrar una tabla o columna se trata como eliminarla y crear una nueva.
* Soportar llaves foráneas, índices personalizados o triggers.
* Conservar cambios manuales hechos en la base de datos cuando se reconstruye una tabla.
* Ordenar o limitar resultados a voluntad (`order_by`, `limit`).

## Objetivos 🎯
### Corto plazo
* Soporte para valores por defecto.
* Renombres explícitos sin pérdida de datos.
* Soporte para llaves foráneas, índices y triggers.
* CLI con `makemigrations` y `migrate`.

### Mediano plazo
* `order_by`, `limit` y más filtros.
* Relaciones entre modelos.
* Inspección del esquema de bases de datos existentes.

### Largo plazo
* CLI para administración de aplicaciones web e integración con APIs externas.

## Desarrollo 🛠️
```bash
cargo test
```

## Licencia 📄
Consulta el archivo [LICENSE](LICENSE).
