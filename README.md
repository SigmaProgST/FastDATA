# FastDATA
### Version 0.1.1
### Version 0.1.1
**English** | [Español](README.es.md)

Generate SQLite migrations from Rust structs and work with your data through a small, typed ORM inspired by Django's design principles 🐍.

## Design principle 📐

Practicality and safety when writing and maintaining Rust code to model, migrate and query SQLite databases 🛢️.

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/b09c3704-d393-4455-bf37-1b08bfdaf5b9" />

## What it does ✅

* Defines tables in Rust with `#[derive(Model)]`.
* Detects schema changes and generates the corresponding `.sql` and `.json` files.
* Stores migration snapshots in the `snapshots/` folder of the application.
* Applies pending migrations to a SQLite database.
* Inserts, reads, updates and deletes data through model handles.
* Converts query results into typed Rust structs or returns raw values.
* Groups operations into atomic transactions and cascades: all changes are committed together or rolled back.
* Accepts column values as tuples, arrays, vectors, `HashMap`s or `BTreeMap`s. A `fields!` macro is not required.

## Requirements 🧰

* Rust 1.85 or newer.
* A C compiler (SQLite is built with the project through `rusqlite`'s `bundled` feature).

## Installation 📦

Add FastDATA to your `Cargo.toml`:

```toml
[dependencies]
fastdata = { git = "https://github.com/SigmaProgST/FastDATA", tag = "v0.1.1" }
```

## Quick start 🚀

The following code belongs in your application's `src/main.rs`:

```rust
use fastdata::prelude::*;

#[derive(Debug, Model)]
struct User {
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
    // Pass model types directly. You do not need models![User].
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

For several models, pass their types to the same macro:

```rust
make_migrations!(User, Post, Comment)?;
```

To choose a project directory explicitly:

```rust
make_migrations!(in "./my_app"; User, Post)?;
db.migrate("./my_app")?;
```

The macro delegates schema preparation to `Database::make_migrations`; it collects each model's schema internally. `models!` remains available as a compatibility helper, but is not needed for the normal workflow.

## CRUD examples 🧩

These examples assume `users` is a table handle created with `db.model::<User>()`.

### Insert: tuple, list or dictionary

```rust
use std::collections::{BTreeMap, HashMap};
use fastdata::Value;

// A tuple of named values. Each value can have a different Rust type.
let ana = users.create((
    ("email", "ana@example.com"),
    ("name", "Ana"),
    ("age", 30),
    ("active", true),
))?;

// A Vec can contain mixed types by converting them to Value.
let values = vec![
    ("email", Value::from("luis@example.com")),
    ("name", Value::from("Luis")),
    ("age", Value::from(19)),
    ("active", Value::from(true)),
];
let luis = users.create(values)?;

// HashMap with borrowed string keys.
let values = HashMap::from([
    ("email", Value::from("maria@example.com")),
    ("name", Value::from("María")),
    ("age", Value::from(27)),
    ("active", Value::from(true)),
]);
let maria = users.create(values)?;

// HashMap with owned String keys can be passed by reference.
let values = HashMap::from([
    (String::from("email"), Value::from("eva@example.com")),
    (String::from("name"), Value::from("Eva")),
    (String::from("age"), Value::from(22)),
    (String::from("active"), Value::from(true)),
]);
let eva = users.create(&values)?;

// BTreeMap is supported too.
let values = BTreeMap::from([
    ("email", Value::from("noe@example.com")),
    ("name", Value::from("Noé")),
    ("age", Value::from(28)),
    ("active", Value::from(true)),
]);
let noe = users.create(values)?;
```

For a collection containing different value types, use `Value::from(...)` as in the list and dictionary examples. Arrays and vectors whose values all share one Rust type can be passed without explicitly converting them to `Value`.

### Save a model instance

`save` inserts when the auto-increment key is `0`, and updates when the primary key already exists:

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

### Query

```rust
// All rows, decoded into User structs.
let everyone: Vec<User> = users.all_typed()?;

// Raw rows, decoded as Vec<Value>.
let raw_rows = users.all()?;

// Equality and comparisons.
let ana = users.filter(Filter::eq("id", ana_id)).first_typed()?;
let adults = users.filter(Filter::gt("age", 17)).all_typed()?;
let minors = users.filter(Filter::lt("age", 18)).all_typed()?;

// Combine conditions with AND / OR.
let active_adults = users
    .filter(Filter::gt("age", 17).and(Filter::eq("active", true)))
    .all_typed()?;
```

`first()` and `first_typed()` return at most one matching row, ordered by primary key.

### Update

```rust
// A tuple of column/value pairs.
users.filter(("id", ana_id)).update((("age", 32), ("name", "Ana D.")))?;

// A vector of values.
users.filter(("id", ana_id)).update(vec![("age", 33)])?;

// A dictionary of values.
let patch = HashMap::from([("age", Value::from(34))]);
users.filter(("id", ana_id)).update(patch)?;
```

### Delete

```rust
users.filter(("id", ana_id)).delete()?;
```

## Transactions and cascades 🔒

A transaction commits all its operations together. If any operation returns an error, the transaction is rolled back:

```rust
db.transaction(|tx| {
    let mut users = tx.model::<User>();
    let eva = users.create((("email", "eva@example.com"), ("name", "Eva"), ("age", 22), ("active", true)))?;
    users.filter(("id", eva)).update(("age", 23))?;
    users.filter(("id", ana_id)).delete()?;
    Ok(())
})?;
```

A cascade queues operations for one or more models and executes them in a single transaction:

```rust
db.cascade([
    Query::insert::<User>((("email", "sara@example.com"), ("name", "Sara"), ("age", 40), ("active", true))),
    Query::update::<User>(("age", 41), Filter::eq("name", "Sara")),
    Query::delete::<User>(Filter::lt("age", 18)),
    Query::select::<User>(Filter::eq("active", true)),
])?;
```

## Model attributes and supported types 🧱

| Attribute | Effect |
|---|---|
| `#[table_name = "..."]` | Overrides the table name. |
| `#[pk]` | Marks the primary key (one per model). |
| `#[unique]` | Adds a unique constraint. |
| `#[autoincrement]` | Requires `#[pk]` and an integer column. |

| Rust field type | SQLite type |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` | `INTEGER` |
| `bool` | `INTEGER` |
| `f32`, `f64` | `REAL` |
| `String` | `TEXT` |
| `Vec<u8>` | `BLOB` |
| `Value` | `ANY` |
| `Option<T>` | Allows `NULL` for a supported `T`. |

## What it does NOT do ❌

* Preserve data automatically when renaming a table or column. A rename is currently interpreted as dropping the old object and creating a new one.
* Support foreign-key relationships, custom indexes or triggers.
* Preserve manual schema changes when a table is rebuilt by a migration.
* Provide `order_by`, arbitrary `limit` or a large set of SQL operators yet.

## Roadmap 🎯

### Short term

* Default column values.
* Explicit renames without data loss.
* Foreign keys, indexes and triggers.
* CLI commands for `makemigrations` and `migrate`.

### Mid term

* `order_by`, `limit` and additional filters.
* Model relationships.
* Inspection of existing database schemas.

### Long term

* CLI tools for web application administration and integration with external APIs.

## Demo and development 🛠️

The standalone demo is `demo.rs` at the repository root, outside both library crates (`fastdata/` and `fastdata_macros/`). It demonstrates model creation, file-backed SQLite connections, migrations, tuple/list/dictionary inputs, typed and raw queries, updates, transactions and cascades.

Run it from the repository root:

```bash
cargo run --bin demo
```

Run the test suite:

```bash
cargo test --workspace
```

## License 📄

See [LICENSE](LICENSE).
