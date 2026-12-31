# FastDATA
### Versión 0.1.0
[English](README.md) | **Español**
Genera migraciones a SQLite a partir de structs en Rust, inspirado en los principios de diseño de Django 🐍.

## Principio de diseño 📐
Practicidad y seguridad al escribir y mantener código Rust para modelar y evolucionar bases de datos en SQLite 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## Qué hace ✅
* Define tablas en código Rust usando structs con la macro `#[derive(Model)]`. (Ejemplo)
```rust
use orm_core::{migrate::{make_migrations, migrate}, models, Model};

#[allow(dead_code)]
#[derive(Model)]
#[table_name = "productos"]
struct Producto {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    codigo: String,
    precio: Option<f64>, // Option permite NULL
}

fn main() -> orm_core::Result<()> {
    let proyecto = env!("CARGO_MANIFEST_DIR");
    make_migrations(&models![Producto], proyecto)?;

    let mut db = rusqlite::Connection::open("app.db")?;
    migrate(&mut db, proyecto)?;
    Ok(())
}
```
* Crea, elimina o modifica las tablas definidas con `#[derive(Model)]`.
* Agrega, modifica o elimina columnas en esas tablas.
* Detecta cambios y genera el archivo `.sql` correspondiente.
* Guarda los cambios de cada migración en una carpeta `snapshots` dentro de tu proyecto.
* Aplica las migraciones pendientes.

## Qué NO hace ❌
* Consultar, insertar o actualizar datos.
* Preservar datos al renombrar: renombrar una tabla o columna se trata como eliminarla y crear una nueva.
* Soportar llaves foráneas, índices personalizados o triggers.
* Conservar cambios manuales hechos en la base de datos cuando se reconstruye una tabla.

## Objetivos 🎯
### Corto plazo
* Soporte para valores por defecto.
* Renombres explícitos sin pérdida de datos.
* Soporte para llaves foráneas, índices y triggers.
* CLI con `makemigrations` y `migrate`.

### Mediano plazo
* Consultas, inserciones y actualizaciones atómicas y seguras desde los modelos.
* Inspección del esquema de bases de datos existentes.

### Largo plazo
* CLI para administración de aplicaciones web e integración con APIs externas.
