//! High-level query returned by the methods that `#[derive(Model)]` generates.
use crate::{
    Filter, IntoFilters, IntoValues, Model, Result,
    sqlite::{Statement, dql, pool},
};
use std::marker::PhantomData;

/// A pending query over model `M`; nothing executes until `all`, `first`, `update`, or `delete` is called.
#[must_use = "a query does nothing until `all`, `first`, `update` or `delete` is called"]
pub struct Query<M: Model> {
    filter: Filter,
    /// `(column_name, descending)` pairs; earlier entries take precedence.
    order: Vec<(String, bool)>,
    limit: Option<usize>,
    /// Set to `true` when `AND`/`OR` receives a query carrying its own `order` or `limit`, causing execution to fail.
    nested_modifiers: bool,
    _model: PhantomData<M>,
}

impl<M: Model> Clone for Query<M> {
    fn clone(&self) -> Self {
        Self {
            filter: self.filter.clone(),
            order: self.order.clone(),
            limit: self.limit,
            nested_modifiers: self.nested_modifiers,
            _model: PhantomData,
        }
    }
}

/// What `AND` and `OR` accept: another `Query<M>` of the same model, or a `Filter` expression.
pub trait Condition<M: Model> {
    /// Converts a condition into its underlying `Filter` and flags whether query modifiers would be lost.
    /// - Returns: `(Filter, bool)` (the extracted filter and `true` if `order` or `limit` would be discarded by nesting).
    /// - Panics/Errors: None.
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Condition, Filter};
    /// let (_filter, lossy) = Condition::<User>::into_condition(Filter::All);
    /// assert!(!lossy);
    /// ```
    fn into_condition(self) -> (Filter, bool);
}
impl<M: Model> Condition<M> for Query<M> {
    fn into_condition(self) -> (Filter, bool) {
        let lossy = self.nested_modifiers || self.limit.is_some() || !self.order.is_empty();
        (self.filter, lossy)
    }
}
impl<M: Model> Condition<M> for Filter {
    fn into_condition(self) -> (Filter, bool) {
        (self, false)
    }
}

#[allow(non_snake_case)]
impl<M: Model> Query<M> {
    /// Creates a new pending query initialized with the given filter.
    /// - `filter`: Initial filter expression or value convertible via `IntoFilters`.
    /// - Returns: `Self` (a `Query<M>` with no ordering, no limit, and no nested modifiers).
    /// - Panics/Errors: None.
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All);
    /// ```
    pub fn new(filter: impl IntoFilters) -> Self {
        Self {
            filter: filter.into_filters(),
            order: Vec::new(),
            limit: None,
            nested_modifiers: false,
            _model: PhantomData,
        }
    }

    /// Combines this query with another condition using logical `AND` (left-to-right grouping: `a.OR(b).AND(c)` is `(a OR b) AND c`).
    /// - `other`: Another `Query<M>` or `Filter` to combine.
    /// - Returns: `Self` (updated query with the combined filter and propagated `nested_modifiers` flag).
    /// - Panics/Errors: None (deferred until execution if `other` carried `order` or `limit`).
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).AND(Filter::All);
    /// ```
    pub fn AND(mut self, other: impl Condition<M>) -> Self {
        let (filter, lossy) = other.into_condition();
        self.filter = self.filter.and(filter);
        self.nested_modifiers |= lossy;
        self
    }

    /// Combines this query with another condition using logical `OR`.
    /// - `other`: Another `Query<M>` or `Filter` to combine.
    /// - Returns: `Self` (updated query with the combined filter and propagated `nested_modifiers` flag).
    /// - Panics/Errors: None (deferred until execution if `other` carried `order` or `limit`).
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).OR(Filter::All);
    /// ```
    pub fn OR(mut self, other: impl Condition<M>) -> Self {
        let (filter, lossy) = other.into_condition();
        self.filter = self.filter.or(filter);
        self.nested_modifiers |= lossy;
        self
    }

    /// Appends an ascending sort key; earlier calls take precedence.
    /// - `col`: Column name to sort by in ascending order.
    /// - Returns: `Self` (updated query with the sort key appended).
    /// - Panics/Errors: None (column validation happens when building the SQL statement).
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).order_by_asc("name");
    /// ```
    pub fn order_by_asc(mut self, col: impl Into<String>) -> Self {
        self.order.push((col.into(), false));
        self
    }

    /// Appends a descending sort key; earlier calls take precedence.
    /// - `col`: Column name to sort by in descending order.
    /// - Returns: `Self` (updated query with the sort key appended).
    /// - Panics/Errors: None (column validation happens when building the SQL statement).
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).order_by_desc("id");
    /// ```
    pub fn order_by_desc(mut self, col: impl Into<String>) -> Self {
        self.order.push((col.into(), true));
        self
    }

    /// Alias for `order_by_asc`.
    /// - `col`: Column name to sort by in ascending order.
    /// - Returns: `Self` (updated query with the sort key appended).
    /// - Panics/Errors: None.
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).sort_by_asc("name");
    /// ```
    pub fn sort_by_asc(self, col: impl Into<String>) -> Self {
        self.order_by_asc(col)
    }

    /// Alias for `order_by_desc`.
    /// - `col`: Column name to sort by in descending order.
    /// - Returns: `Self` (updated query with the sort key appended).
    /// - Panics/Errors: None.
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).sort_by_desc("id");
    /// ```
    pub fn sort_by_desc(self, col: impl Into<String>) -> Self {
        self.order_by_desc(col)
    }

    /// Sets the maximum number of rows to return when executing a read query.
    /// - `n`: Maximum row count for the `LIMIT` clause.
    /// - Returns: `Self` (updated query with `limit` set to `Some(n)`).
    /// - Panics/Errors: None (refused later if `update` or `delete` is called).
    ///
    /// ```
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// use fastdata::{Filter, Query};
    /// let _q: Query<User> = Query::new(Filter::All).limit(10);
    /// ```
    pub fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    /// Rejects queries that nested another query carrying `order_by` or `limit` inside `AND`/`OR`.
    /// - Returns: `Result<()>` (`Ok(())` when no lossy nesting occurred).
    /// - Panics/Errors: Returns `Err` if `self.nested_modifiers` is `true`.
    fn check_nesting(&self) -> Result<()> {
        if self.nested_modifiers {
            return Err(
                "order_by y limit van en la consulta principal, no dentro de AND/OR".into(),
            );
        }
        Ok(())
    }

    /// Ensures the query is safe for `update` or `delete` by disallowing nested modifiers, `order_by`, and `limit`.
    /// - Returns: `Result<()>` (`Ok(())` when only filter conditions are present).
    /// - Panics/Errors: Returns `Err` if `nested_modifiers` is `true` or if `limit` or `order` is set.
    fn check_write(&self) -> Result<()> {
        self.check_nesting()?;
        if self.limit.is_some() || !self.order.is_empty() {
            return Err("update y delete no admiten order_by ni limit".into());
        }
        Ok(())
    }

    /// Builds the parameterized `SELECT` statement including any `ORDER BY` and `LIMIT` clauses.
    /// - Returns: `Result<Statement>` (ready-to-execute SQL statement with bound parameters).
    /// - Panics/Errors: Propagates errors from `check_nesting`, `dql::select`, or `column` validation.
    fn statement(&self) -> Result<Statement> {
        self.check_nesting()?;
        dql::select_ordered(&M::schema(), &self.filter, &self.order, self.limit)
    }

    /// Executes the query and decodes every matching row into model `M`.
    /// - Returns: `Result<Vec<M>>` (all matching rows in query order).
    /// - Panics/Errors: Propagates errors from `statement`, `Database::connect`, `fetch`, or `M::from_row`.
    ///
    /// ```no_run
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{Filter, Query};
    /// let _users: Vec<User> = Query::<User>::new(Filter::All).all()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn all(self) -> Result<Vec<M>> {
        let statement = self.statement()?;
        pool::with(|db| db.fetch_map(statement, M::from_row))
    }

    /// Executes the query with `LIMIT 1`, defaulting to ascending primary-key order if no sort key was set.
    /// - Returns: `Result<Option<M>>` (`Some(row)` if at least one row matched, otherwise `None`).
    /// - Panics/Errors: Propagates errors from `all`.
    ///
    /// ```no_run
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{Filter, Query};
    /// let _first: Option<User> = Query::<User>::new(Filter::All).first()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn first(mut self) -> Result<Option<M>> {
        self.limit = Some(1);
        if self.order.is_empty() {
            self.order = dql::primary_key_order(&M::schema());
        }
        Ok(self.all()?.into_iter().next())
    }

    /// Updates every matching row with the given values and returns the number of affected rows.
    /// - `values`: Column-value assignments convertible via `IntoValues`.
    /// - Returns: `Result<usize>` (count of modified rows).
    /// - Panics/Errors: Returns `Err` if the query has `order_by`, `limit`, or nested modifiers, or propagates errors from `Database::connect` and `update`.
    ///
    /// ```no_run
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{Filter, Query};
    /// let _updated = Query::<User>::new(Filter::All).update([("name", "Ana")])?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn update<'v>(self, values: impl IntoValues<'v>) -> Result<usize> {
        self.check_write()?;
        pool::write(|db| db.update::<M>(values, self.filter))
    }

    /// Deletes every matching row and returns the number of removed rows.
    /// - Returns: `Result<usize>` (count of deleted rows).
    /// - Panics/Errors: Returns `Err` if the query has `order_by`, `limit`, or nested modifiers, or propagates errors from `Database::connect` and `delete`.
    ///
    /// ```no_run
    /// # use fastdata::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> fastdata::Result<()> {
    /// use fastdata::{Filter, Query};
    /// let _deleted = Query::<User>::new(Filter::All).delete()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn delete(self) -> Result<usize> {
        self.check_write()?;
        pool::write(|db| db.delete::<M>(self.filter))
    }
}
