//! Ordered queue of queries.
use super::Query;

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
    /// # use orm_core::{Database, Model, QueryCascade};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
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
    /// # use orm_core::{Database, Model, Filter, Query, QueryCascade};
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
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
