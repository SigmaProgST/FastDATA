//! Parameterized `WHERE` conditions.
use super::column;
use crate::{Result, Table, Value};

/// Represents a composable, parameterized SQL `WHERE` clause condition.
#[derive(Debug, Clone)]
pub enum Filter {
    /// Matches all rows (must be requested explicitly, renders as `1`).
    All,
    /// Equality comparison using SQLite's `IS` operator so `NULL` values match properly.
    Eq(String, Value),
    Gt(String, Value),
    Lt(String, Value),
    And(Box<Filter>, Box<Filter>),
    Or(Box<Filter>, Box<Filter>),
}

impl Filter {
    /// Creates an equality filter comparing `col` against `v` using `IS`.
    /// - `col`: Column name to filter on.
    /// - `v`: Value convertible into `Value` to compare against.
    /// - Returns: `Self` (`Filter::Eq` variant).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::sqlite::Filter;
    /// let _f = Filter::eq("id", 1);
    /// ```
    pub fn eq(col: &str, v: impl Into<Value>) -> Self { Self::Eq(col.into(), v.into()) }

    /// Creates a greater-than (`>`) filter comparing `col` against `v`.
    /// - `col`: Column name to filter on.
    /// - `v`: Value convertible into `Value` to compare against.
    /// - Returns: `Self` (`Filter::Gt` variant).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::sqlite::Filter;
    /// let _f = Filter::gt("age", 18);
    /// ```
    pub fn gt(col: &str, v: impl Into<Value>) -> Self { Self::Gt(col.into(), v.into()) }

    /// Creates a less-than (`<`) filter comparing `col` against `v`.
    /// - `col`: Column name to filter on.
    /// - `v`: Value convertible into `Value` to compare against.
    /// - Returns: `Self` (`Filter::Lt` variant).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::sqlite::Filter;
    /// let _f = Filter::lt("price", 100.0);
    /// ```
    pub fn lt(col: &str, v: impl Into<Value>) -> Self { Self::Lt(col.into(), v.into()) }

    /// Combines this filter with `other` using logical `AND`.
    /// - `other`: Second filter condition to combine.
    /// - Returns: `Self` (`Filter::And` wrapping both conditions).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::sqlite::Filter;
    /// let _f = Filter::eq("active", true).and(Filter::gt("age", 18));
    /// ```
    pub fn and(self, other: Self) -> Self { Self::And(Box::new(self), Box::new(other)) }

    /// Combines this filter with `other` using logical `OR`.
    /// - `other`: Second filter condition to combine.
    /// - Returns: `Self` (`Filter::Or` wrapping both conditions).
    /// - Panics/Errors: None.
    ///
    /// ```ignore
    /// # use crate::sqlite::Filter;
    /// let _f = Filter::eq("role", "admin").or(Filter::eq("role", "mod"));
    /// ```
    pub fn or(self, other: Self) -> Self { Self::Or(Box::new(self), Box::new(other)) }

    /// Renders this filter into a SQL condition string with `?` placeholders, appending values to `params`.
    /// - `table`: Table schema used to validate referenced column names.
    /// - `params`: Mutable parameter vector populated in placeholder order.
    /// - Returns: `Result<String>` (rendered SQL expression without the leading `WHERE`).
    /// - Panics/Errors: Returns `Err` if any referenced column does not exist in `table`.
    pub(crate) fn render(&self, table: &Table, params: &mut Vec<Value>) -> Result<String> {
        let mut compare = |col: &str, op: &str, v: &Value| -> Result<String> {
            let col = column(table, col)?;
            params.push(v.clone());
            Ok(format!("{col} {op} ?"))
        };
        Ok(match self {
            Self::All => "1".into(),
            // IS también compara con NULL
            Self::Eq(c, v) => compare(c, "IS", v)?,
            Self::Gt(c, v) => compare(c, ">", v)?,
            Self::Lt(c, v) => compare(c, "<", v)?,
            Self::And(a, b) => format!("({} AND {})", a.render(table, params)?, b.render(table, params)?),
            Self::Or(a, b) => format!("({} OR {})", a.render(table, params)?, b.render(table, params)?),
        })
    }
}

impl<V: Into<Value>> From<(&str, V)> for Filter {
    fn from((column, value): (&str, V)) -> Self {
        Filter::eq(column, value)
    }
}
