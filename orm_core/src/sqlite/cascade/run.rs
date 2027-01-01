//! Execution of queued queries.
use super::{query::QueryStep, CascadeError, Query, QueryResult};
use crate::{Database, Result, Tx};

impl Database {
    /// Runs every query in one `Immediate` transaction: all or nothing.
    /// - `queries`: A `QueryCascade`, array or vector of queries.
    /// - Returns: One result per step.
    /// - Panics/Errors: Returns a `CascadeError` naming the failed step.
    ///
    /// ```no_run
    /// # use orm_core::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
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
    /// # use orm_core::{Database, Model, Filter, Query};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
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
