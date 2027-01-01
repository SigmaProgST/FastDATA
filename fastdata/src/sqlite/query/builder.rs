//! High-level query returned by the methods that `#[derive(Model)]` generates.
use std::marker::PhantomData;
use crate::{sqlite::{column, dql, Statement}, Database, Filter, IntoFilters, IntoValues, Model, Result};

/// A pending query over model `M`. Nothing runs until `all`, `first`, `update` or `delete`.
#[must_use = "a query does nothing until `all`, `first`, `update` or `delete` is called"]
pub struct Query<M: Model> {
    filter: Filter,
    order: Vec<(String, bool)>,
    limit: Option<usize>,
    /// Set when `AND`/`OR` received a query that had its own order or limit.
    nested_modifiers: bool,
    _model: PhantomData<M>,
}

impl<M: Model> Clone for Query<M> {
    fn clone(&self) -> Self {
        Self { filter: self.filter.clone(), order: self.order.clone(), limit: self.limit, nested_modifiers: self.nested_modifiers, _model: PhantomData }
    }
}

/// What `AND` and `OR` accept: another query of the same model, or a `Q` expression.
pub trait Condition<M: Model> {
    /// Returns the filter, and whether order or limit would be lost by nesting it.
    fn into_condition(self) -> (Filter, bool);
}
impl<M: Model> Condition<M> for Query<M> {
    fn into_condition(self) -> (Filter, bool) {
        let lossy = self.nested_modifiers || self.limit.is_some() || !self.order.is_empty();
        (self.filter, lossy)
    }
}
impl<M: Model> Condition<M> for Filter {
    fn into_condition(self) -> (Filter, bool) { (self, false) }
}

#[allow(non_snake_case)]
impl<M: Model> Query<M> {
    pub fn new(filter: impl IntoFilters) -> Self {
        Self { filter: filter.into_filters(), order: Vec::new(), limit: None, nested_modifiers: false, _model: PhantomData }
    }

    /// Both conditions. Chains group from left to right: `a.OR(b).AND(c)` is `(a OR b) AND c`.
    pub fn AND(mut self, other: impl Condition<M>) -> Self {
        let (filter, lossy) = other.into_condition();
        self.filter = self.filter.and(filter);
        self.nested_modifiers |= lossy;
        self
    }

    /// Either condition.
    pub fn OR(mut self, other: impl Condition<M>) -> Self {
        let (filter, lossy) = other.into_condition();
        self.filter = self.filter.or(filter);
        self.nested_modifiers |= lossy;
        self
    }

    /// Adds an ascending sort key; earlier calls take precedence.
    pub fn order_by_asc(mut self, col: impl Into<String>) -> Self { self.order.push((col.into(), false)); self }
    /// Adds a descending sort key; earlier calls take precedence.
    pub fn order_by_desc(mut self, col: impl Into<String>) -> Self { self.order.push((col.into(), true)); self }
    /// Same as `order_by_asc`.
    pub fn sort_by_asc(self, col: impl Into<String>) -> Self { self.order_by_asc(col) }
    /// Same as `order_by_desc`.
    pub fn sort_by_desc(self, col: impl Into<String>) -> Self { self.order_by_desc(col) }
    pub fn limit(mut self, n: usize) -> Self { self.limit = Some(n); self }

    fn check_nesting(&self) -> Result<()> {
        if self.nested_modifiers {
            return Err("order_by y limit van en la consulta principal, no dentro de AND/OR".into());
        }
        Ok(())
    }

    /// `update` and `delete` cannot honor order or limit, so they refuse them
    /// instead of silently touching more rows than requested.
    fn check_write(&self) -> Result<()> {
        self.check_nesting()?;
        if self.limit.is_some() || !self.order.is_empty() {
            return Err("update y delete no admiten order_by ni limit".into());
        }
        Ok(())
    }

    fn statement(&self) -> Result<Statement> {
        self.check_nesting()?;
        let table = M::schema();
        let mut s = dql::select(&table, &self.filter)?;
        let mut keys = Vec::new();
        for (col, desc) in &self.order {
            keys.push(format!("{} {}", column(&table, col)?, if *desc { "DESC" } else { "ASC" }));
        }
        if !keys.is_empty() { s.sql.push_str(&format!(" ORDER BY {}", keys.join(", "))); }
        if let Some(n) = self.limit { s.sql.push_str(&format!(" LIMIT {n}")); }
        Ok(s)
    }

    /// Runs the query and returns every match.
    pub fn all(self) -> Result<Vec<M>> {
        let statement = self.statement()?;
        Database::connect()?.fetch(statement)?.into_iter().map(M::from_row).collect()
    }

    /// Returns the first match, by primary key unless another order was given.
    pub fn first(mut self) -> Result<Option<M>> {
        self.limit = Some(1);
        if self.order.is_empty() {
            if let Some(pk) = M::schema().columns.into_iter().find(|c| c.is_pk) {
                self.order.push((pk.name, false));
            }
        }
        Ok(self.all()?.into_iter().next())
    }

    /// Updates every match and returns how many rows changed.
    pub fn update<'v>(self, values: impl IntoValues<'v>) -> Result<usize> {
        self.check_write()?;
        Database::connect()?.update::<M>(values, self.filter)
    }

    /// Deletes every match and returns how many rows were removed.
    pub fn delete(self) -> Result<usize> {
        self.check_write()?;
        Database::connect()?.delete::<M>(self.filter)
    }
}
