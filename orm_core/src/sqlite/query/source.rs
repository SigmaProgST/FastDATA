//! Where a query runs: a database or an open transaction.
use super::Objects;
use crate::{sqlite::Statement, Database, Model, Result, Row, Tx};

/// Execution target of a query.
pub enum Source<'a> {
    /// Each write opens its own transaction.
    Db(&'a mut Database),
    /// Writes join the surrounding transaction.
    Tx(&'a Tx<'a>),
}

impl<'a> From<&'a mut Database> for Source<'a> {
    fn from(db: &'a mut Database) -> Self { Self::Db(db) }
}

impl<'a> From<&'a Tx<'a>> for Source<'a> {
    fn from(tx: &'a Tx<'a>) -> Self { Self::Tx(tx) }
}

impl Source<'_> {
    /// Borrows this target again for a shorter time.
    /// - `self`: Target to reborrow.
    /// - Returns: A new `Source` tied to this borrow.
    /// - Panics/Errors: None.
    pub(crate) fn reborrow(&mut self) -> Source<'_> {
        match self {
            Self::Db(db) => Source::Db(db),
            Self::Tx(tx) => Source::Tx(tx),
        }
    }

    /// Runs a read-only statement.
    /// - `statement`: Parameterized `SELECT`.
    /// - Returns: The matching rows.
    /// - Panics/Errors: Returns `Err` if SQLite fails.
    pub(crate) fn fetch(&self, statement: Statement) -> Result<Vec<Row>> {
        match self {
            Self::Db(db) => db.fetch(statement),
            Self::Tx(tx) => tx.fetch(statement),
        }
    }

    /// Runs atomic work on the current or a new transaction.
    /// - `work`: Closure receiving the transaction.
    /// - Returns: The closure result.
    /// - Panics/Errors: Returns `Err` if the work or the commit fails.
    pub(crate) fn atomic<T>(&mut self, work: impl FnOnce(&Tx) -> Result<T>) -> Result<T> {
        match self {
            Self::Db(db) => db.transaction(work),
            Self::Tx(tx) => work(tx),
        }
    }
}

impl Database {
    /// Returns the table handle of model `M`.
    /// - `self`: Database borrowed while the handle lives.
    /// - Returns: `Objects<'_, M>`.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let users = db.model::<User>();
    /// let _all = users.all();
    /// # Ok(())
    /// # }
    /// ```
    pub fn model<M: Model>(&mut self) -> Objects<'_, M> {
        Objects::new(Source::Db(self))
    }
}

impl Tx<'_> {
    /// Returns the table handle of model `M` inside this transaction.
    /// - `self`: Open transaction.
    /// - Returns: `Objects<'_, M>`.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// db.transaction(|tx| {
    ///     tx.model::<User>().create(&[("name", "Ana".into())])
    /// })?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn model<M: Model>(&self) -> Objects<'_, M> {
        Objects::new(Source::Tx(self))
    }
}
