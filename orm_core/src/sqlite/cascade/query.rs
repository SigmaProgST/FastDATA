//! A single step of a cascade.
use crate::{sqlite::{dml, dql, Statement}, Filter, Model, Result, Row, Value};

/// Outcome of one cascade step, in the order queued.
#[derive(Debug, PartialEq)]
pub enum QueryResult {
    /// Rowid of the inserted row.
    Inserted(i64),
    /// Number of rows updated.
    Updated(usize),
    /// Number of rows deleted.
    Deleted(usize),
    /// Selected rows.
    Rows(Vec<Row>),
}

/// Kind of operation, used to run and report a step.
#[derive(Debug, Clone, Copy)]
pub(crate) enum QueryStep { Insert, Update, Delete, Select }

/// A validated, parameterized operation waiting to run.
pub struct Query {
    pub(crate) step: QueryStep,
    pub(crate) table: String,
    pub(crate) statement: Result<Statement>,
}

impl Query {
    /// Queues an insert.
    /// - `values`: Columns to set.
    /// - Returns: The query; validation errors surface on execution.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let _q = Query::insert::<User>(&[("name", "Ana".into())]);
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert<M: Model>(values: &[(&str, Value)]) -> Self {
        let table = M::schema();
        let statement = dml::insert(&table, values);
        Self { step: QueryStep::Insert, table: table.name, statement }
    }

    /// Queues an update.
    /// - `values`: Columns to set; `filter`: rows to change.
    /// - Returns: The query.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let _q = Query::update::<User>(&[("name", "Eva".into())], Filter::eq("id", 1));
    /// # Ok(())
    /// # }
    /// ```
    pub fn update<M: Model>(values: &[(&str, Value)], filter: Filter) -> Self {
        let table = M::schema();
        let statement = dml::update(&table, values, &filter);
        Self { step: QueryStep::Update, table: table.name, statement }
    }

    /// Queues a delete.
    /// - `filter`: Rows to remove.
    /// - Returns: The query.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let _q = Query::delete::<User>(Filter::lt("id", 10));
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete<M: Model>(filter: Filter) -> Self {
        let table = M::schema();
        let statement = dml::delete(&table, &filter);
        Self { step: QueryStep::Delete, table: table.name, statement }
    }

    /// Queues a select.
    /// - `filter`: Rows to read.
    /// - Returns: The query.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let _q = Query::select::<User>(Filter::All);
    /// # Ok(())
    /// # }
    /// ```
    pub fn select<M: Model>(filter: Filter) -> Self {
        let table = M::schema();
        let statement = dql::select(&table, &filter);
        Self { step: QueryStep::Select, table: table.name, statement }
    }
}
