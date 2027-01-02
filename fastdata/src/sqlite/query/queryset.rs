//! Filtered, chainable queries.
use super::Source;
use crate::{
    Filter, IntoValues, Model, Result, Row,
    sqlite::{dml, dql},
};
use std::marker::PhantomData;

/// A filtered query over model `M`; nothing runs until a terminal method.
pub struct QuerySet<'a, M: Model> {
    source: Source<'a>,
    condition: Filter,
    model: PhantomData<M>,
}

impl<'a, M: Model> QuerySet<'a, M> {
    /// Creates a query set.
    /// - `source`: Execution target; `condition`: initial filter.
    /// - Returns: The query set.
    /// - Panics/Errors: None.
    pub(crate) fn new(source: Source<'a>, condition: Filter) -> Self {
        Self {
            source,
            condition,
            model: PhantomData,
        }
    }

    /// Narrows the query with `AND`.
    /// - `other`: Extra condition.
    /// - Returns: The updated query set.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _q = db.model::<User>().filter(Filter::gt("id", 1)).and(Filter::lt("id", 9));
    /// # Ok(())
    /// # }
    /// ```
    pub fn and(mut self, other: Filter) -> Self {
        self.condition = self.condition.and(other);
        self
    }

    /// Widens the query with `OR`.
    /// - `other`: Alternative condition.
    /// - Returns: The updated query set.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _q = db.model::<User>().filter(Filter::eq("id", 1)).or(Filter::eq("id", 2));
    /// # Ok(())
    /// # }
    /// ```
    pub fn or(mut self, other: Filter) -> Self {
        self.condition = self.condition.or(other);
        self
    }

    /// Django-style chaining; same as `and`.
    /// - `other`: Extra condition.
    /// - Returns: The updated query set.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _q = db.model::<User>().filter(Filter::gt("id", 1)).filter(Filter::eq("name", "Ana"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn filter(self, other: impl Into<Filter>) -> Self {
        self.and(other.into())
    }

    /// Returns the matching rows.
    /// - `self`: Query to run.
    /// - Returns: Raw rows.
    /// - Panics/Errors: Returns `Err` on unknown columns or SQLite failures.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _rows = db.model::<User>().filter(Filter::All).all()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn all(self) -> Result<Vec<Row>> {
        self.source
            .fetch(dql::select(&M::schema(), &self.condition)?)
    }

    /// Returns the matching rows as `M`.
    /// - `self`: Query to run.
    /// - Returns: Typed instances.
    /// - Panics/Errors: Returns `Err` if the query or decoding fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let users: Vec<User> = db.model::<User>().filter(Filter::All).all_typed()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn all_typed(self) -> Result<Vec<M>> {
        let statement = dql::select(&M::schema(), &self.condition)?;
        self.source.fetch_map(statement, M::from_row)
    }

    /// Returns the first match ordered by primary key.
    /// - `self`: Query to run.
    /// - Returns: A row, or `None`.
    /// - Panics/Errors: Returns `Err` if the query fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _row = db.model::<User>().filter(Filter::All).first()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn first(self) -> Result<Option<Row>> {
        let table = M::schema();
        let order = dql::primary_key_order(&table);
        let statement = dql::select_ordered(&table, &self.condition, &order, Some(1))?;
        Ok(self.source.fetch(statement)?.into_iter().next())
    }

    /// Returns the first match as `M`.
    /// - `self`: Query to run.
    /// - Returns: An instance, or `None`.
    /// - Panics/Errors: Returns `Err` if the query or decoding fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let _user = db.model::<User>().filter(Filter::All).first_typed()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn first_typed(self) -> Result<Option<M>> {
        self.first()?.map(M::from_row).transpose()
    }

    /// Updates every matching row atomically.
    /// - `values`: Columns to set.
    /// - Returns: Number of rows changed.
    /// - Panics/Errors: Returns `Err` if the update fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// db.model::<User>().filter(Filter::eq("id", 1)).update(("name", "Eva"))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update<'v>(mut self, values: impl IntoValues<'v>) -> Result<usize> {
        let values = &values.into_values()[..];
        let statement = dml::update(&M::schema(), values, &self.condition)?;
        self.source.atomic(|tx| tx.execute(statement))
    }

    /// Deletes every matching row atomically.
    /// - `self`: Query selecting the rows.
    /// - Returns: Number of rows deleted.
    /// - Panics/Errors: Returns `Err` if the delete fails.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// db.model::<User>().filter(Filter::eq("id", 1)).delete()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(mut self) -> Result<usize> {
        let statement = dml::delete(&M::schema(), &self.condition)?;
        self.source.atomic(|tx| tx.execute(statement))
    }
}
