//! Connection management: every operation executes inside a transaction.
use std::{path::Path, time::Duration};
use rusqlite::{params_from_iter, Connection, TransactionBehavior};
use crate::{migrate, sqlite::{dml, dql, Filter, Statement}, Model, Result, Row, Value};

/// SQLite database wrapper configured for transactional operations with foreign keys and WAL enabled.
pub struct Database {
    /// Underlying SQLite connection initialized with a 5s busy timeout, WAL journal mode, foreign keys on, and `synchronous = FULL`.
    conn: Connection,
}

impl Database {
    /// Opens a SQLite database at the given path and applies default connection settings.
    /// - `path`: Filesystem path to the SQLite database file.
    /// - Returns: `Result<Self>` (configured `Database` instance on success).
    /// - Panics/Errors: Returns `Err` if opening the file or applying pragma settings fails.
    ///
    /// ```ignore
    /// # use crate::Database;
    /// let db = Database::open("test.db");
    /// let _ = db;
    /// ```
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::configure(Connection::open(path)?)
    }

    /// Opens an in-memory SQLite database and applies default connection settings.
    /// - Returns: `Result<Self>` (configured in-memory `Database` instance).
    /// - Panics/Errors: Returns `Err` if creating the connection or applying pragma settings fails.
    ///
    /// ```ignore
    /// # use crate::Database;
    /// let db = Database::open_in_memory().unwrap();
    /// let _ = db;
    /// ```
    pub fn open_in_memory() -> Result<Self> {
        Self::configure(Connection::open_in_memory()?)
    }

    /// Configures timeout and SQLite pragmas on an opened connection.
    /// - `conn`: Raw `rusqlite::Connection` to configure.
    /// - Returns: `Result<Self>` (wrapped `Database` with WAL, `foreign_keys = ON`, and `synchronous = FULL`).
    /// - Panics/Errors: Returns `Err` if setting the busy timeout or executing pragma statements fails.
    fn configure(conn: Connection) -> Result<Self> {
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = FULL;")?;
        Ok(Self { conn })
    }

    /// Runs a read on the connection.
    /// - `s`: Parameterized select.
    /// - Returns: The rows.
    /// - Panics/Errors: Returns `Err` if the query fails.
    pub(crate) fn fetch(&self, s: Statement) -> Result<Vec<Row>> {
        query(&self.conn, s)
    }

    /// Runs pending schema migrations found in the specified project directory.
    /// - `project`: Path to the project root containing migrations.
    /// - Returns: `Result<Vec<String>>` (names/identifiers of applied migrations).
    /// - Panics/Errors: Returns `Err` if reading migration files or executing them fails.
    ///
    /// ```ignore
    /// # use crate::Database;
    /// let mut db = Database::open_in_memory().unwrap();
    /// let _applied = db.migrate(".");
    /// ```
    pub fn migrate(&mut self, project: impl AsRef<Path>) -> Result<Vec<String>> {
        migrate::migrate(&mut self.conn, project)
    }

    /// Executes a closure inside an immediate all-or-nothing transaction.
    /// - `work`: Closure receiving a transaction handle; commits on `Ok`, rolls back on `Err` or panic.
    /// - Returns: `Result<T>` (value returned by `work` after commit).
    /// - Panics/Errors: Returns `Err` if starting the transaction, running `work`, or committing fails.
    ///
    /// ```ignore
    /// # use crate::Database;
    /// let mut db = Database::open_in_memory().unwrap();
    /// let res: i32 = db.transaction(|_tx| Ok(42)).unwrap();
    /// assert_eq!(res, 42);
    /// ```
    pub fn transaction<T>(&mut self, work: impl FnOnce(&Tx) -> Result<T>) -> Result<T> {
        let tx = Tx(self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?);
        let value = work(&tx)?;
        tx.0.commit()?;
        Ok(value)
    }

    /// Inserts a single row for model `M` within its own transaction.
    /// - `values`: Column-name and value pairs to insert.
    /// - Returns: `Result<i64>` (SQLite rowid of the newly inserted row).
    /// - Panics/Errors: Returns `Err` if building, executing, or committing the insert fails.
    ///
    /// ```ignore
    /// # use crate::{Database, Model, Value};
    /// # fn example<M: Model>(db: &mut Database, values: &[(&str, Value)]) {
    /// let _id = db.insert::<M>(values);
    /// # }
    /// ```
    pub fn insert<M: Model>(&mut self, values: &[(&str, Value)]) -> Result<i64> {
        self.transaction(|tx| tx.insert::<M>(values))
    }

    /// Updates rows matching `filter` for model `M` within its own transaction.
    /// - `values`: Column-name and value pairs to update.
    /// - `filter`: Condition selecting which rows to modify.
    /// - Returns: `Result<usize>` (number of updated rows).
    /// - Panics/Errors: Returns `Err` if building, executing, or committing the update fails.
    ///
    /// ```ignore
    /// # use crate::{Database, Model, Value, sqlite::Filter};
    /// # fn example<M: Model>(db: &mut Database, values: &[(&str, Value)], filter: Filter) {
    /// let _count = db.update::<M>(values, filter);
    /// # }
    /// ```
    pub fn update<M: Model>(&mut self, values: &[(&str, Value)], filter: Filter) -> Result<usize> {
        self.transaction(|tx| tx.update::<M>(values, filter))
    }

    /// Deletes rows matching `filter` for model `M` within its own transaction.
    /// - `filter`: Condition selecting which rows to delete.
    /// - Returns: `Result<usize>` (number of deleted rows).
    /// - Panics/Errors: Returns `Err` if building, executing, or committing the delete fails.
    ///
    /// ```ignore
    /// # use crate::{Database, Model, sqlite::Filter};
    /// # fn example<M: Model>(db: &mut Database, filter: Filter) {
    /// let _count = db.delete::<M>(filter);
    /// # }
    /// ```
    pub fn delete<M: Model>(&mut self, filter: Filter) -> Result<usize> {
        self.transaction(|tx| tx.delete::<M>(filter))
    }

    /// Selects rows matching `filter` for model `M` directly on the connection.
    /// - `filter`: Condition selecting which rows to retrieve.
    /// - Returns: `Result<Vec<Row>>` (rows returned as vectors of `Value`).
    /// - Panics/Errors: Returns `Err` if building, preparing, executing the query, or decoding a value fails.
    ///
    /// ```ignore
    /// # use crate::{Database, Model, sqlite::Filter};
    /// # fn example<M: Model>(db: &Database, filter: Filter) {
    /// let _rows = db.select::<M>(filter);
    /// # }
    /// ```
    pub fn select<M: Model>(&self, filter: Filter) -> Result<Vec<Row>> {
        query(&self.conn, dql::select(&M::schema(), &filter)?)
    }
}

/// Active SQLite transaction handle used to run grouped DML and DQL operations.
pub struct Tx<'a>(rusqlite::Transaction<'a>);

impl Tx<'_> {
    /// Inserts a single row for model `M` inside this transaction.
    /// - `values`: Column-name and value pairs to insert.
    /// - Returns: `Result<i64>` (SQLite rowid of the newly inserted row).
    /// - Panics/Errors: Returns `Err` if building or executing the insert statement fails.
    ///
    /// ```ignore
    /// # use crate::{Model, Tx, Value};
    /// # fn example<M: Model>(tx: &Tx<'_>, values: &[(&str, Value)]) {
    /// let _id = tx.insert::<M>(values);
    /// # }
    /// ```
    pub fn insert<M: Model>(&self, values: &[(&str, Value)]) -> Result<i64> {
        self.execute(dml::insert(&M::schema(), values)?)?;
        Ok(self.0.last_insert_rowid())
    }

    /// Updates rows matching `filter` for model `M` inside this transaction.
    /// - `values`: Column-name and value pairs to update.
    /// - `filter`: Condition selecting which rows to modify.
    /// - Returns: `Result<usize>` (number of updated rows).
    /// - Panics/Errors: Returns `Err` if building or executing the update statement fails.
    ///
    /// ```ignore
    /// # use crate::{Model, Tx, Value, sqlite::Filter};
    /// # fn example<M: Model>(tx: &Tx<'_>, values: &[(&str, Value)], filter: Filter) {
    /// let _count = tx.update::<M>(values, filter);
    /// # }
    /// ```
    pub fn update<M: Model>(&self, values: &[(&str, Value)], filter: Filter) -> Result<usize> {
        self.execute(dml::update(&M::schema(), values, &filter)?)
    }

    /// Deletes rows matching `filter` for model `M` inside this transaction.
    /// - `filter`: Condition selecting which rows to delete.
    /// - Returns: `Result<usize>` (number of deleted rows).
    /// - Panics/Errors: Returns `Err` if building or executing the delete statement fails.
    ///
    /// ```ignore
    /// # use crate::{Model, Tx, sqlite::Filter};
    /// # fn example<M: Model>(tx: &Tx<'_>, filter: Filter) {
    /// let _count = tx.delete::<M>(filter);
    /// # }
    /// ```
    pub fn delete<M: Model>(&self, filter: Filter) -> Result<usize> {
        self.execute(dml::delete(&M::schema(), &filter)?)
    }

    /// Selects rows matching `filter` for model `M` inside this transaction.
    /// - `filter`: Condition selecting which rows to retrieve.
    /// - Returns: `Result<Vec<Row>>` (rows returned as vectors of `Value`).
    /// - Panics/Errors: Returns `Err` if building, preparing, executing the query, or decoding a value fails.
    ///
    /// ```ignore
    /// # use crate::{Model, Tx, sqlite::Filter};
    /// # fn example<M: Model>(tx: &Tx<'_>, filter: Filter) {
    /// let _rows = tx.select::<M>(filter);
    /// # }
    /// ```
    pub fn select<M: Model>(&self, filter: Filter) -> Result<Vec<Row>> {
        query(&self.0, dql::select(&M::schema(), &filter)?)
    }

    /// Runs an insert and reports the new rowid.
    /// - `s`: Parameterized insert.
    /// - Returns: The rowid.
    /// - Panics/Errors: Returns `Err` if SQLite rejects the statement.
    pub(crate) fn execute_insert(&self, s: Statement) -> Result<i64> {
        self.execute(s)?;
        Ok(self.0.last_insert_rowid())
    }

    /// Runs a read inside this transaction.
    /// - `s`: Parameterized select.
    /// - Returns: The rows.
    /// - Panics/Errors: Returns `Err` if the query fails.
    pub(crate) fn fetch(&self, s: Statement) -> Result<Vec<Row>> {
        query(&self.0, s)
    }

    /// Makes `work` atomic within the surrounding transaction.
    /// - `work`: Statements to group.
    /// - Returns: The closure result.
    /// - Panics/Errors: Returns `Err` if `work` fails, after undoing it.
    pub(crate) fn savepoint<T>(&self, work: impl FnOnce() -> Result<T>) -> Result<T> {
        self.0.execute_batch("SAVEPOINT cascade")?;
        let result = work();
        if result.is_err() {
            self.0.execute_batch("ROLLBACK TO cascade")?;
        }
        self.0.execute_batch("RELEASE cascade")?;
        result
    }

    /// Executes a parameterized SQL statement within this transaction.
    /// - `s`: Prepared SQL text and bound parameter list.
    /// - Returns: `Result<usize>` (number of rows affected).
    /// - Panics/Errors: Returns `Err` if SQLite fails to execute the statement.
    pub(crate) fn execute(&self, s: Statement) -> Result<usize> {
        Ok(self.0.execute(&s.sql, params_from_iter(s.params))?)
    }
}

/// Prepares and runs a query, decoding every returned row into a `Row`.
/// - `conn`: Active SQLite connection or transaction deref.
/// - `s`: SQL query string and bound parameters.
/// - Returns: `Result<Vec<Row>>` (collected rows with columns read as `Value`).
/// - Panics/Errors: Returns `Err` if preparing, querying, advancing rows, or reading column values fails.
fn query(conn: &Connection, s: Statement) -> Result<Vec<Row>> {
    let mut stmt = conn.prepare(&s.sql)?;
    let width = stmt.column_count();
    let mut rows = stmt.query(params_from_iter(s.params))?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        out.push((0..width).map(|i| Value::read(row.get_ref(i)?)).collect::<Result<Row>>()?);
    }
    Ok(out)
}