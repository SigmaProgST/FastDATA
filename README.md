# FastDATA
### Version 0.1.1
**English** | [Español](README.es.md)

Generate SQLite migrations from Rust structs, inspired by Django’s design principles 🐍.

## Design principle 📐
Practicality and safety when writing and maintaining Rust code to model and evolve SQLite databases 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## What it does ✅
* Defines tables in Rust code with the `#[derive(Model)]` macro.
* Detects changes and generates the corresponding `.sql` and `.json` files.
* Stores the changes of each migration in a `snapshots` folder inside your project.
* Applies pending migrations.
* Inserts, queries, updates and deletes data from your models.
* Groups operations into transactions and cascades: all or nothing.

## Requirements 🧰
* Rust 1.85 or later.
* A C compiler (SQLite is built along with the project).

## Installation 📦
```toml
[dependencies]
orm_core = { git = "https://github.com/SigmaProgST/FastDATA", tag = "v0.1.1" }
```

## Use cases 🚀
The snippets go inside `fn main() -> orm_core::Result<()>`.

### Model and setup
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

### Insert
```rust
// From fields
let ana = users.create(fields!(name = "Ana", age = 30))?;

// From an instance (id = 0 means new)
let luis = users.save(&User { id: 0, name: "Luis".into(), age: 15 })?;
```

### Query
```rust
// Everything
let everyone = users.all_typed()?;

// Filtered
let adults = users.filter(Filter::gt("age", 17)).all_typed()?;

// The first match
let found = users.filter(Filter::eq("id", ana)).first_typed()?;
```

### Update
```rust
// Every row matching the filter
users.filter(Filter::eq("id", ana)).update(fields!(age = 31))?;

// An already saved instance
if let Some(mut user) = users.filter(Filter::eq("id", luis)).first_typed()? {
    user.age = 16;
    users.save(&user)?;
}
```

### Delete
```rust
users.filter(Filter::eq("id", luis)).delete()?;
```

### Transaction
Everything is committed together; if anything fails, it is rolled back.

```rust
db.transaction(|tx| {
    let mut users = tx.model::<User>();
    let eva = users.create(fields!(name = "Eva", age = 22))?;
    users.filter(Filter::eq("id", eva)).update(fields!(age = 23))?;
    users.filter(Filter::eq("id", ana)).delete()?;
    Ok(())
})?;
```

### Cascade
A list of operations, on one or more models, in a single transaction.

```rust
db.cascade([
    Query::insert::<User>(fields!(name = "Sara", age = 40)),
    Query::update::<User>(fields!(age = 41), Filter::eq("name", "Sara")),
    Query::delete::<User>(Filter::lt("age", 18)),
])?;
```

## Attributes and types 🧩
| Attribute | Effect |
|---|---|
| `#[table_name = "..."]` | Changes the table name |
| `#[pk]` | Primary key (only one) |
| `#[unique]` | Unique value |
| `#[autoincrement]` | Requires `#[pk]` and an integer |

| Rust | SQLite |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `bool` | `INTEGER` |
| `f32`, `f64` | `REAL` |
| `String` | `TEXT` |
| `Vec<u8>` | `BLOB` |
| `Value` | `ANY` |
| `Option<T>` | Allows `NULL` |

## What it does NOT do ❌
* Preserve data on renames: renaming a table or column is treated as dropping it and creating a new one.
* Support foreign keys, custom indexes or triggers.
* Keep manual changes made to the database when a table is rebuilt.
* Sort or limit results as you wish (`order_by`, `limit`).

## Goals 🎯
### Short term
* Support for default values.
* Explicit renames without data loss.
* Support for foreign keys, indexes and triggers.
* CLI with `makemigrations` and `migrate`.

### Mid term
* `order_by`, `limit` and more filters.
* Relationships between models.
* Schema inspection of existing databases.

### Long term
* CLI for web application administration and integration with external APIs.

## Development 🛠️
```bash
cargo test
```

## License 📄
See the [LICENSE](LICENSE) file.
