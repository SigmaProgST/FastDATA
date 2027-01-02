//! Table-level operations for one model.
use super::{QuerySet, Source, save::save};
use crate::{Filter, IntoValues, Model, Result, Row, sqlite::dql};
use std::marker::PhantomData;

/// Handle to the table of model `M`.
pub struct Objects<'a, M: Model> {
    source: Source<'a>,
    model: PhantomData<M>,
}

impl<'a, M: Model> Objects<'a, M> {
    /// Creates a handle over an execution target.
    /// - `source`: Database or transaction.
    /// - Returns: The handle.
    /// - Panics/Errors: None.
    pub(crate) fn new(source: Source<'a>) -> Self {
        Self {
            source,
            model: PhantomData,
        }
    }

    /// Inserts a row from column/value pairs.
    /// - `values`: Columns to set.
    /// - Returns: The rowid of the new row.
    /// - Panics/Errors: Returns `Err` on unknown columns or constraint failures.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let id = db.model::<User>().create(("name", "Ana"))?;
    /// assert!(id > 0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn create<'v>(&mut self, values: impl IntoValues<'v>) -> Result<i64> {
        let values = &values.into_values()[..];
        self.source.atomic(|tx| tx.insert::<M>(values))
    }

    /// Updates the row with the same primary key, or inserts it.
    /// - `item`: Instance to persist.
    /// - Returns: Integer primary key or new rowid; `0` after updating a row with a non-integer key.
    /// - Panics/Errors: Returns `Err` if the write fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let user = User { id: 0, name: "Ana".into() };
    /// let _id = db.model::<User>().save(&user)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn save(&mut self, item: &M) -> Result<i64> {
        self.source.atomic(|tx| save(tx, item))
    }

    /// Returns every row.
    /// - `self`: Table handle.
    /// - Returns: Raw rows.
    /// - Panics/Errors: Returns `Err` if the query fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _rows = db.model::<User>().all()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn all(&self) -> Result<Vec<Row>> {
        self.source.fetch(dql::select(&M::schema(), &Filter::All)?)
    }

    /// Returns every row as `M`.
    /// - `self`: Table handle.
    /// - Returns: Typed instances.
    /// - Panics/Errors: Returns `Err` if the query or decoding fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let users: Vec<User> = db.model::<User>().all_typed()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn all_typed(&self) -> Result<Vec<M>> {
        let statement = dql::select(&M::schema(), &Filter::All)?;
        self.source.fetch_map(statement, M::from_row)
    }

    /// Starts a filtered query without consuming the handle.
    /// - `condition`: `WHERE` condition.
    /// - Returns: A `QuerySet` borrowing this handle.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let mut users = db.model::<User>();
    /// let _ana = users.filter(Filter::eq("name", "Ana")).first_typed()?;
    /// let _rest = users.filter(Filter::gt("id", 1)).all()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn filter(&mut self, condition: impl Into<Filter>) -> QuerySet<'_, M> {
        QuerySet::new(self.source.reborrow(), condition.into())
    }
}
