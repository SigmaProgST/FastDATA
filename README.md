# FastDATA
### Version 0.1.1
**English** | [Español](README.es.md)
Generate SQLite migrations from Rust structs, inspired by Django’s design principles 🐍.

## Design principle 📐
Practicality and safety when writing and maintaining Rust code to model and evolve SQLite databases 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## What it does ✅
* Defines tables in Rust code using structs with the `#[derive(Model)]` macro. (Example)
```rust
use orm_core::{migrate::{make_migrations, migrate}, models, Model};

#[allow(dead_code)]
#[derive(Model)]
#[table_name = "products"]
struct Product {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    code: String,
    price: Option<f64>, // Option allows NULL
}

fn main() -> orm_core::Result<()> {
    let project = env!("CARGO_MANIFEST_DIR");
    make_migrations(&models![Product], project)?;

    let mut db = rusqlite::Connection::open("app.db")?;
    migrate(&mut db, project)?;
    Ok(())
}
```
* Creates, drops or modifies the tables defined with `#[derive(Model)]`.
* Adds, modifies or removes columns in those tables.
* Query, insert or update data.
* Detects changes and generates the corresponding `.sql` file.
* Stores the changes of each migration in a `snapshots` folder inside your project.
* Applies pending migrations.

## What it does NOT do ❌
* Preserve data on renames: renaming a table or column is treated as dropping it and creating a new one.
* Support foreign keys, custom indexes or triggers.
* Keep manual changes made to the database when a table is rebuilt.

## Goals 🎯
### Short term
* Support for default values.
* Explicit renames without data loss.
* Support for foreign keys, indexes and triggers.
* CLI with `makemigrations` and `migrate`.

### Mid term
* Atomic and safe queries, inserts and updates from the models.
* Schema inspection of existing databases.

### Long term
* CLI for web application administration and integration with external APIs.
