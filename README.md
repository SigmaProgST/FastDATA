# FastDATA
### Version 0.1.2
**English** | [Español](README.es.md)

FastDATA is a lightweight Rust ORM for SQLite. Define tables as Rust `struct`s with `#[derive(Model)]`, then insert, query, update and delete records through a typed API and composable filters—without writing SQL for common operations.

## Contents

- [Requirements](#requirements)
- [Install the CLI](#install-the-cli)
- [Quick start](#quick-start)
- [Configuration: `fastdata.toml`](#configuration-fastdatatoml)
- [Models and data types](#models-and-data-types)
- [Queries and operators](#queries-and-operators)
- [CRUD](#crud)
- [Migrations](#migrations)
- [Integrity and security](#integrity-and-security)
- [CLI commands](#cli-commands)
- [Low-level API and transactions](#low-level-api-and-transactions)
- [Recommended project layout](#recommended-project-layout)
- [Limitations and cautions](#limitations-and-cautions)

<img width="2000" height="2000" alt="fastdata_logo" src="https://github.com/user-attachments/assets/57dc4d52-e323-4948-a6fd-eaea42b6c0fb" />

## Requirements

- Rust **1.85 or later** (the workspace uses Rust edition 2024).
- Cargo, installed with Rust.
- A C compiler supported by your platform. `rusqlite` is built with its `bundled` feature, which includes SQLite.
- Read/write access to the project directory and the configured database path.

FastDATA uses SQLite; `driver = "sqlite"` is currently the only supported driver.

## Install the CLI

Clone or download this repository. From the repository root (the directory containing `Cargo.toml` and `fastdata_cli/`), install the executable:

```bash
cargo install --path ./fastdata_cli
```

Verify it is available:

```bash
fastdata help
```

To run it without a global installation, use Cargo from the repository root:

```bash
cargo run -p fastdata_cli -- help
cargo run -p fastdata_cli -- init
```

> Run `fastdata ...` commands from **your application root**, not the FastDATA repository, except when installing or building the CLI.

### Add the library to an application

Add the library dependency to your application's `Cargo.toml`. Adjust the path to the actual location of the repository:

```toml
[dependencies]
fastdata = { path = "../FastDATA/fastdata" }
```

The CLI and library are separate components: installing the CLI does not automatically add the library dependency to your application.

## Quick start

### 1. Create a Rust application

```bash
cargo new shop
cd shop
```

Add the `fastdata` dependency to `Cargo.toml` as shown above.

### 2. Initialize FastDATA

```bash
fastdata init
```

This creates `fastdata.toml` in the current working directory. If the file already exists, `init` fails without touching it.

### 3. Define a model

In `src/main.rs`:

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
    role: Option<String>,
    age: i32,
    active: bool,
    phone: Option<String>,
}

fn main() -> fastdata::Result<()> {
    Ok(())
}
```

`#[derive(Model)]` implements the mapping and generates field query methods. `#[table_name]` is optional; without it, the table name is the struct name in lowercase.

### 4. Check model discovery

```bash
fastdata models
```

The CLI parses the `.rs` files listed in `[models].paths`; it does not compile the project to discover models. If a model is missing, check the configured paths and the discovery limitations in [Configuration](#configuration-fastdatatoml).

### 5. Generate and apply the first migration

```bash
fastdata migrate make
fastdata migrate up
```

`make` creates SQL and a snapshot for the schema change. `up` applies pending migrations to the configured database.

### 6. Insert and query data

Add this to `main`:

```rust
fn main() -> fastdata::Result<()> {
    let user = User::insert((
        ("email", "ana@example.com"),
        ("name", "Ana"),
        ("age", 28_i32),
        ("active", true),
    ))?;

    println!("Created: {user:?}");

    let active_adults = User::active(true)
        .AND(User::age__gte(18))
        .order_by_asc("name")
        .all()?;

    for user in active_adults {
        println!("{}", user.name);
    }
    Ok(())
}
```

Run the application with `cargo run` from the `shop` directory.

## Configuration: `fastdata.toml`

The file is looked up in the current working directory and its parents. `fastdata init` creates this template:

```toml
[database]
path_database = "./database/app.db"
driver = "sqlite"

[project]
language = "es"

[migrations]
path = "."

[models]
paths = ["src"]
```

| Key | Required | Description |
|---|---:|---|
| `[database].path_database` | No | SQLite path. Defaults to `./database/app.db`; relative to the project root. |
| `[database].driver` | No | Must be `sqlite`, the only supported driver. |
| `[project].language` | No | Reserved metadata; currently does not change behavior. |
| `[models].paths` | No | List of `.rs` files and/or directories scanned by the CLI. Defaults to `src`. |

Multiple model paths are supported:

```toml
[models]
paths = ["src/models", "src/audit.rs"]
```

Directories are scanned recursively. To use a different configuration file, set `FASTDATA_CONFIG` to its path:

```bash
# Linux/macOS
FASTDATA_CONFIG=./config/fastdata.toml fastdata config

# PowerShell
$env:FASTDATA_CONFIG = ".\config\fastdata.toml"
fastdata config
```

The configuration file must exist for `config`, `models`, migrations and database operations through the library. Run `fastdata init` first.

### Project paths

The **project root** is the folder that holds `fastdata.toml`. FastDATA looks for it in the current folder and its parents, and resolves every relative path (database, migrations, models) against that root. The CLI, the API and the macros use the same folders from any subdirectory. No absolute paths are stored, so the project can be moved or renamed.

| Key | Default | Description |
|---|---|---|
| `[migrations].path` | `.` | Folder that holds `migrations/` and `snapshots/`. |
| `[project].root` | `.` | Root, relative to the file's folder. Useful when `FASTDATA_CONFIG` points into a subfolder (`root = ".."`). |

To run a binary from outside the project, set `FASTDATA_CONFIG`.

When a mandatory field is added to a table with rows, those rows receive `0`, `0.0`, `''` or an empty blob. Later inserts must still provide the field. If the field is `#[unique]` and there is more than one row, the migration fails and nothing changes.

## Models and data types

### Supported attributes

```rust
#[derive(Debug, Default, Model)]
#[table_name = "products"]
struct Product {
    #[pk]
    #[autoincrement]
    id: i64,
    #[unique]
    sku: String,
    name: String,
    price: f64,
    stock: u32,
    image: Option<Vec<u8>>,
}
```

| Attribute | Effect / rule |
|---|---|
| `#[derive(Model)]` | Implements `fastdata::Model` and generates the model's associated methods. |
| `#[table_name = "..."]` | Sets the SQL table name. Defaults to the struct name in lowercase. |
| `#[pk]` | Marks the primary key. Only one is supported per model; composite keys are not supported. It cannot be `Option<T>`. |
| `#[unique]` | Adds a uniqueness constraint to the column. |
| `#[autoincrement]` | Generates an integer; requires `#[pk]` and an integer type. |

### Field types

| Rust type | FastDATA column type |
|---|---|
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `usize` | `Int` |
| `String` | `Text` |
| `bool` | `Bool` |
| `f32`, `f64` | `Float` |
| `Vec<u8>` | `Blob` |
| `fastdata::Value` (or imported `Value`) | `Any` |
| `Option<T>` for any supported type above | Nullable column of the inner type |

`Option<T>` fields may be `None`, stored as SQL `NULL`. Non-optional fields are required on insert, except omitted autoincrement fields that SQLite generates.

Do not use these field names because they conflict with generated methods: `all`, `create`, `insert`, `delete`, `query`, `order_by_asc`, `order_by_desc`, `limit`, `schema`, `to_values`, `from_row`.

## Queries and operators

FastDATA provides two query levels:

1. **Typed fluent API**: methods generated from field names (`User::age__gte(18)`). This is the most convenient option for common queries.
2. **`Q` expressions**: useful for reusable or dynamic filters (`Q::gte("age", 18)`).

A query is built first and executed when you call `.all()`, `.first()`, `.update()` or `.delete()`.

### Available comparisons

For a field named `age`:

| Method | Meaning |
|---|---|
| `User::age(value)` / `age__eq(value)` | Equal. `age(value)` is the shortcut. |
| `age__ne(value)` | Not equal. |
| `age__gt(value)`, `age__gte(value)` | Greater / greater than or equal. |
| `age__lt(value)`, `age__lte(value)` | Less / less than or equal. |
| `age__between(min, max)` | Inclusive range. |
| `age__is_in(iter)` / `age__not_in(iter)` | Is / is not in a collection. |
| `age__is_null()` / `age__is_not_null()` | Is `NULL` / is not `NULL`. |
| `name__contains(text)` | Contains text; `%` and `_` are treated literally. |
| `name__like(pattern)` | SQL `LIKE` pattern; `%` and `_` are wildcards. |

`contains` and `like` use SQLite's `LIKE` comparison. They do not promise Unicode normalization or accent removal.

### AND / OR and nesting

Chain conditions fluently. Combinations are grouped from left to right; nest a query to express explicit precedence:

```rust
// active AND age >= 18
let adults = User::active(true)
    .AND(User::age__gte(18))
    .all()?;

// active AND (adult OR admin)
let allowed = User::active(true)
    .AND(
        User::age__gte(18)
            .OR(User::role("admin"))
    )
    .all()?;

// (active OR admin) AND age >= 18
let other = User::active(true)
    .OR(User::role("admin"))
    .AND(User::age__gte(18))
    .all()?;
```

The last expression means `(active OR admin) AND age >= 18`, not `active OR (admin AND age >= 18)`. `AND` and `OR` accept another query for the same model or a `Q`/`Filter` expression. Do not nest queries that already have `order_by` or `limit` inside `AND`/`OR`; the engine rejects this to avoid silently losing those modifiers.

### `Q` API for dynamic filters

```rust
use fastdata::prelude::*;

let condition = Q::eq("active", true)
    .AND(
        Q::gte("age", 18)
            .OR(Q::eq("role", "admin"))
    );

let users = User::query(condition)
    .order_by_asc("name")
    .limit(50)
    .all()?;
```

Filter expressions can also be combined with `.and(...)` / `.or(...)` or with the `&` / `|` operators on `Filter`.

### Optional filters

```rust
let min_age: Option<i32> = Some(18);
let role: Option<&str> = None;

let mut query = User::active(true);
if let Some(age) = min_age {
    query = query.AND(User::age__gte(age));
}
if let Some(role) = role {
    query = query.AND(User::role(role));
}
let result = query.all()?;
```

### Ordering, limits and reads

```rust
let sorted = User::order_by_asc("name").all()?;
let newest = User::order_by_desc("id").limit(20).all()?;
let first = User::email("ana@example.com").first()?; // Result<Option<User>>
let all = User::all()?;                              // Result<Vec<User>>
```

`first()` limits the query to one row and, if no order was specified, uses the primary key ascending when one exists. Column names passed to `order_by_*` are validated against the schema.

## CRUD

The examples below assume the `User` model above and belong inside a function returning `fastdata::Result<()>`.

### Create

With a complete struct:

```rust
let created = User::create(User {
    email: "ana@example.com".into(),
    name: "Ana".into(),
    age: 28,
    active: true,
    ..Default::default()
})?;
```

With field/value pairs (tuples or `set!`):

```rust
let created = User::insert(set! {
    "email" => "luis@example.com",
    "name" => "Luis",
    "age" => 17_i32,
    "active" => true,
})?;

// A tuple of pairs is also accepted:
let another = User::insert((("email", "eva@example.com"), ("name", "Eva"), ("age", 22_i32), ("active", true)))?;
```

Both forms return the stored record (`User`), including its generated key. Omitted optional fields are stored as `NULL`; all other required fields must be supplied.

### Read

```rust
let users = User::all()?;
let one = User::id(1_i64).first()?;
let team = User::role__is_in(["admin", "editor"]).all()?;
let no_phone = User::phone__is_null().all()?;
let names = User::name__contains("an").order_by_asc("name").limit(25).all()?;
```

### Update

```rust
// One record
let changed = User::id(created.id)
    .update(set! { "name" => "Ana María", "age" => 29_i32 })?;

// Every matching record; returns the number of changed rows
let disabled = User::age__lt(18)
    .update(set! { "active" => false })?;

// Set and clear a nullable field
User::id(created.id).update(set! { "phone" => "3001234567" })?;
User::id(created.id).update(set! { "phone" => None::<String> })?;
```

### Delete

```rust
let deleted = User::id(created.id).delete()?;
let inactive_deleted = User::active(false).delete()?;
```

`update` and `delete` return the number of affected rows. They affect **every matching row** and do not accept `.order_by_*()` or `.limit()`. Check the filter before running a bulk write.

## Migrations

FastDATA maintains two directories in the project root:

- `migrations/`: numbered SQL files, such as `0001.sql`.
- `snapshots/`: JSON schema-change operations associated with each migration.

Typical workflow:

```bash
# After creating or changing a #[derive(Model)] struct
fastdata models        # inspect discovered schema
fastdata migrate make  # generate a migration if the schema changed
# Review the SQL and back up the database before proceeding
fastdata migrate up    # apply pending migrations
```

If there are no changes, `migrate make` reports that the schema is unchanged and creates no migration. Do not edit snapshots manually.

### Changes that need care

| Model change | Consideration |
|---|---|
| Add a nullable (`Option<T>`) column | Usually can be added to an existing table. Always review the generated SQL. |
| Add a required column to a table that already has rows | Existing rows are filled with the empty value of the type (see Project paths). |
| Remove a column | The migration removes that column and its data. |
| Remove a model from the discovered set | May generate `DROP TABLE`; that table's data is lost. |
| Rename a field/table | Do not assume it will be recognized as a rename; inspect the SQL. A rename interpreted as drop/create can lose data. |

Back up `database/app.db` (or the configured database path) before applying destructive changes. The CLI warns about `Drop` and `DropColumn` operations detected in a newly generated migration.

## Integrity and security

Every new migration is stored with a **sealed** snapshot: it holds the SHA-256 of its `.sql` file, that of the previous snapshot and a seal over its own content.

| Situation | Result |
|---|---|
| A `.sql` file or sealed snapshot is edited | `verify`, `make` and `up` fail. |
| A link is missing or the numbering has gaps | `verify`, `make` and `up` fail. |
| A file already applied to a database changes | `up` fails; `_migrations` stores its checksum. |
| Two processes generate at once | The second fails on `snapshots/.lock`. |
| Git converts line endings to CRLF | Not treated as tampering. |

Files are never overwritten and are published atomically. Projects from earlier versions keep working: unsealed snapshots are accepted only **before** the first sealed one, and cannot be verified until one exists.

The seal detects accidental or unreviewed changes; it is **not a digital signature**: whoever can rewrite the whole chain can reseal it. Keep `migrations/` and `snapshots/` in Git.

## CLI commands

Run all commands from the project directory containing `fastdata.toml`, except when installing/building the CLI.

| Command | Purpose | Needs config |
|---|---|---:|
| `fastdata help` | Prints brief help. | No |
| `fastdata init` | Creates `fastdata.toml` with defaults; never overwrites. | No |
| `fastdata config` | Loads and prints driver, database path, language and model paths. | Yes |
| `fastdata models` | Discovers models and prints table/column names. | Yes |
| `fastdata migrate make` | Discovers models and generates SQL/snapshot when the schema changed. | Yes |
| `fastdata migrate up` | Verifies the history and applies pending migrations. | Yes |
| `fastdata migrate verify` | Checks seals, chain and SQL files without opening the database. | Yes |
| `fastdata migrate` | Alias for `fastdata migrate up`. | Yes |

Example:

```bash
cd /path/to/shop
fastdata init
fastdata config
fastdata models
fastdata migrate make
fastdata migrate up
```

Errors are printed to stderr and the process exits with a non-zero status. CLI messages are currently mostly in Spanish.

In an interactive terminal the CLI highlights generated SQL and shows a progress spinner. Redirected output is plain text; `NO_COLOR=1` disables colors. The classic Windows console (without Windows Terminal) is shown without color.

## Low-level API and transactions

For cases where you need explicit connection control, the library exposes `Database`, `Filter`/`Q` and `Objects`:

```rust
use fastdata::{Database, Filter, Model};

let mut db = Database::connect()?;
let rows = db.select::<User>(Filter::eq("active", true))?;
let id = db.insert::<User>((("email", "db@example.com"), ("name", "DB"), ("age", 20_i32), ("active", true)))?;
let changed = db.update::<User>((("active", false),), Filter::eq("id", id))?;
let removed = db.delete::<User>(Filter::eq("id", id))?;
```

The `Database` API uses low-level filters and rows (`Vec<Value>`/`Row`) for operations such as `select`. For typed models, use the model's static methods or `db.model::<User>()` (`Objects`):

```rust
let mut users = db.model::<User>();
let typed: Vec<User> = users.all_typed()?;
let first: Option<User> = users.filter(Filter::eq("active", true)).first_typed()?;
```

Explicit transaction:

```rust
let mut db = Database::connect()?;
db.transaction(|tx| {
    tx.insert::<User>((("email", "tx@example.com"), ("name", "Tx"), ("age", 30_i32), ("active", true)))?;
    Ok(())
})?;
```

If the closure returns `Err`, the transaction is rolled back. Note: generated static model methods (`User::insert`, query-based `User::update`, etc.) use their own connection and do not run inside an existing `Database` transaction. Use `tx`/`Database` methods to keep operations in the same transaction.

## Recommended project layout

```text
shop/
├── Cargo.toml
├── Cargo.lock
├── fastdata.toml
├── migrations/
│   ├── 0001.sql
│   └── ...
├── snapshots/
│   ├── 0001.json
│   └── ...
├── database/
│   └── app.db          # local data; usually ignored by Git
└── src/
    ├── main.rs
    └── models/
        └── user.rs     # when paths = ["src"]
```

Commit `Cargo.toml`, `Cargo.lock`, `fastdata.toml`, `migrations/` and `snapshots/`. Usually add `database/` to `.gitignore` so local data is not committed. Keep migrations and snapshots in Git so other environments can reproduce the schema.

## Limitations and cautions

- The static API reuses one WAL connection per thread. Each write is durable as soon as it returns; copying it into the `.db` file happens in the background once writes pause for 50 ms (at least every second) and on normal exit. Copy the `-wal` file too when backing up a database in use.
- The static API reuses one connection per thread in WAL mode. To back up a database in use, also copy the `-wal` file or use SQLite `.backup`.
- SQLite only; no ORM relationships, automatic foreign keys or custom indexes exposed through model attributes.
- No `offset` pagination or dedicated count method in the fluent API.
- Bulk `update` and `delete` do not accept ordering or limits.
- Static model queries use their own connection; they do not automatically participate in an existing `Database` transaction.
- CLI discovery parses Rust source code, not compiled output. It does not detect models generated by other macros and does not treat `#[cfg(test)]` blocks as application models.
- Always review generated migrations, especially when columns or tables are removed or changed.

## License

See [LICENSE](LICENSE).
