//! Heterogeneous operations executed as one atomic block.
use std::fmt;
use crate::{sqlite::{dml, dql, Statement}, Database, Filter, IntoValues, Model, Result, Row, Tx};

/// Failure of a cascade step; all its changes were rolled back.
#[derive(Debug)]
pub struct CascadeError {
    /// Position of the failed step, starting at 1.
    pub step: usize,
    pub operation: String,
    pub table: String,
    pub source: Box<dyn std::error::Error>,
}

impl fmt::Display for CascadeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { step, operation, table, source } = self;
        write!(f, "paso {step} ({operation} en '{table}') falló: {source}")
    }
}

impl std::error::Error for CascadeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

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
    /// # use fastdata::{Database, Model, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// let _q = Query::insert::<User>(&[("name", "Ana".into())]);
    /// # Ok(())
    /// # }
    /// ```
    pub fn insert<'v, M: Model>(values: impl IntoValues<'v>) -> Self {
        let values = &values.into_values()[..];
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
    /// # use fastdata::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// let _q = Query::update::<User>(&[("name", "Eva".into())], Filter::eq("id", 1));
    /// # Ok(())
    /// # }
    /// ```
    pub fn update<'v, M: Model>(values: impl IntoValues<'v>, filter: Filter) -> Self {
        let values = &values.into_values()[..];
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
    /// # use fastdata::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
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
    /// # use fastdata::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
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

/// A reusable-by-value queue of operations.
#[derive(Default)]
pub struct QueryCascade(Vec<Query>);

impl QueryCascade {
    /// Creates an empty cascade.
    /// - `self`: None; this is a constructor.
    /// - Returns: The empty cascade.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, QueryCascade};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// let _cascade = QueryCascade::new();
    /// # Ok(())
    /// # }
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a step.
    /// - `query`: Operation to queue.
    /// - Returns: The cascade, for chaining.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter, Query, QueryCascade};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// let _cascade = QueryCascade::new().push(Query::select::<User>(Filter::All));
    /// # Ok(())
    /// # }
    /// ```
    pub fn push(mut self, query: Query) -> Self {
        self.0.push(query);
        self
    }
}

impl IntoIterator for QueryCascade {
    type Item = Query;
    type IntoIter = std::vec::IntoIter<Query>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl Database {
    /// Runs every query in one `Immediate` transaction: all or nothing.
    /// - `queries`: A `QueryCascade`, array or vector of queries.
    /// - Returns: One result per step.
    /// - Panics/Errors: Returns a `CascadeError` naming the failed step.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// let results = db.cascade([
    ///     Query::insert::<User>(&[("name", "Ana".into())]),
    ///     Query::select::<User>(Filter::All),
    /// ])?;
    /// assert_eq!(results.len(), 2);
    /// # Ok(())
    /// # }
    /// ```
    pub fn cascade(&mut self, queries: impl IntoIterator<Item = Query>) -> Result<Vec<QueryResult>> {
        self.transaction(|tx| tx.cascade(queries))
    }
}

impl Tx<'_> {
    /// Runs queries inside this transaction, undoing all of them on failure.
    /// - `queries`: Steps to run in order.
    /// - Returns: One result per step.
    /// - Panics/Errors: Returns a `CascadeError` naming the failed step.
    ///
    /// ```no_run
    /// # use fastdata::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// # let mut db = Database::open_in_memory()?;
    /// db.transaction(|tx| tx.cascade([Query::delete::<User>(Filter::All)]))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn cascade(&self, queries: impl IntoIterator<Item = Query>) -> Result<Vec<QueryResult>> {
        self.savepoint(|| {
            queries.into_iter().enumerate().map(|(i, q)| run_step(self, i + 1, q)).collect()
        })
    }
}

/// Runs one step and labels its error.
/// - `tx`: Transaction; `step`: 1-based position; `query`: operation.
/// - Returns: The step result.
/// - Panics/Errors: Returns `CascadeError` on invalid or failed statements.
fn run_step(tx: &Tx, step: usize, query: Query) -> Result<QueryResult> {
    let Query { step: kind, table, statement } = query;
    statement
        .and_then(|s| {
            Ok(match kind {
                QueryStep::Insert => QueryResult::Inserted(tx.execute_insert(s)?),
                QueryStep::Update => QueryResult::Updated(tx.execute(s)?),
                QueryStep::Delete => QueryResult::Deleted(tx.execute(s)?),
                QueryStep::Select => QueryResult::Rows(tx.fetch(s)?),
            })
        })
        .map_err(|source| {
            CascadeError { step, operation: format!("{kind:?}"), table, source }.into()
        })
}
