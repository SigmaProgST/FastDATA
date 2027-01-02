//! Composable, parameterized WHERE expressions.
use super::column;
use crate::{Result, Table, Value};
use std::ops::{BitAnd, BitOr};

#[derive(Debug, Clone)]
pub enum Filter {
    All,
    Eq(String, Value),
    Ne(String, Value),
    Gt(String, Value),
    Gte(String, Value),
    Lt(String, Value),
    Lte(String, Value),
    In(String, Vec<Value>),
    NotIn(String, Vec<Value>),
    Like(String, Value),
    Contains(String, Value),
    IsNull(String),
    IsNotNull(String),
    And(Box<Filter>, Box<Filter>),
    Or(Box<Filter>, Box<Filter>),
}
/// Short alias used by the public query API.
pub type Q = Filter;

impl Filter {
    pub fn eq(col: &str, v: impl Into<Value>) -> Self {
        Self::Eq(col.into(), v.into())
    }
    pub fn ne(col: &str, v: impl Into<Value>) -> Self {
        Self::Ne(col.into(), v.into())
    }
    pub fn gt(col: &str, v: impl Into<Value>) -> Self {
        Self::Gt(col.into(), v.into())
    }
    pub fn gte(col: &str, v: impl Into<Value>) -> Self {
        Self::Gte(col.into(), v.into())
    }
    pub fn lt(col: &str, v: impl Into<Value>) -> Self {
        Self::Lt(col.into(), v.into())
    }
    pub fn lte(col: &str, v: impl Into<Value>) -> Self {
        Self::Lte(col.into(), v.into())
    }
    pub fn like(col: &str, v: impl Into<Value>) -> Self {
        Self::Like(col.into(), v.into())
    }
    pub fn contains(col: &str, v: impl Into<Value>) -> Self {
        Self::Contains(col.into(), v.into())
    }
    pub fn is_null(col: &str) -> Self {
        Self::IsNull(col.into())
    }
    pub fn is_not_null(col: &str) -> Self {
        Self::IsNotNull(col.into())
    }
    pub fn is_in<I, V>(col: &str, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<Value>,
    {
        Self::In(col.into(), values.into_iter().map(Into::into).collect())
    }
    pub fn not_in<I, V>(col: &str, values: I) -> Self
    where
        I: IntoIterator<Item = V>,
        V: Into<Value>,
    {
        Self::NotIn(col.into(), values.into_iter().map(Into::into).collect())
    }
    /// Inclusive range: `min <= col <= max`.
    pub fn between(col: &str, min: impl Into<Value>, max: impl Into<Value>) -> Self {
        Self::gte(col, min).and(Self::lte(col, max))
    }
    /// Combines two conditions with SQL AND. Can be chained and nested.
    pub fn and(self, other: Self) -> Self {
        Self::And(Box::new(self), Box::new(other))
    }
    /// Combines two conditions with SQL OR. Can be chained and nested.
    pub fn or(self, other: Self) -> Self {
        Self::Or(Box::new(self), Box::new(other))
    }

    /// Uppercase fluent alias: `Q::eq(...).AND(Q::gt(...))`.
    #[allow(non_snake_case)]
    pub fn AND(self, other: Self) -> Self {
        self.and(other)
    }

    /// Uppercase fluent alias: `Q::eq(...).OR(Q::gt(...))`.
    #[allow(non_snake_case)]
    pub fn OR(self, other: Self) -> Self {
        self.or(other)
    }

    /// Appends this condition to `sql` and its bound values to `params`.
    /// - Returns: `Result<()>`; values are never written into the SQL text.
    /// - Panics/Errors: Returns `Err` if a column is not declared in `table`.
    pub(crate) fn render(
        &self,
        table: &Table,
        sql: &mut String,
        params: &mut Vec<Value>,
    ) -> Result<()> {
        match self {
            Self::All => sql.push('1'),
            // `col = NULL` never matches in SQL.
            Self::Eq(c, Value::Null) | Self::IsNull(c) => {
                *sql += &column(table, c)?;
                *sql += " IS NULL";
            }
            Self::Ne(c, Value::Null) | Self::IsNotNull(c) => {
                *sql += &column(table, c)?;
                *sql += " IS NOT NULL";
            }
            Self::Eq(c, v)
            | Self::Ne(c, v)
            | Self::Gt(c, v)
            | Self::Gte(c, v)
            | Self::Lt(c, v)
            | Self::Lte(c, v)
            | Self::Like(c, v) => {
                *sql += &column(table, c)?;
                *sql += match self {
                    Self::Eq(..) => " = ?",
                    Self::Ne(..) => " != ?",
                    Self::Gt(..) => " > ?",
                    Self::Gte(..) => " >= ?",
                    Self::Lt(..) => " < ?",
                    Self::Lte(..) => " <= ?",
                    _ => " LIKE ?",
                };
                params.push(v.clone());
            }
            Self::Contains(c, v) => {
                *sql += &column(table, c)?;
                *sql += " LIKE '%' || ? || '%' ESCAPE '\\'";
                // `%` and `_` are searched literally.
                params.push(match v {
                    Value::Text(t) => Value::Text(
                        t.replace('\\', "\\\\")
                            .replace('%', "\\%")
                            .replace('_', "\\_"),
                    ),
                    other => other.clone(),
                });
            }
            Self::In(c, values) | Self::NotIn(c, values) => {
                let name = column(table, c)?;
                let inside = matches!(self, Self::In(..));
                if values.is_empty() {
                    sql.push(if inside { '0' } else { '1' });
                } else {
                    *sql += &name;
                    *sql += if inside { " IN (?" } else { " NOT IN (?" };
                    *sql += &", ?".repeat(values.len() - 1);
                    sql.push(')');
                    params.extend_from_slice(values);
                }
            }
            Self::And(a, b) | Self::Or(a, b) => {
                sql.push('(');
                a.render(table, sql, params)?;
                *sql += if matches!(self, Self::And(..)) {
                    " AND "
                } else {
                    " OR "
                };
                b.render(table, sql, params)?;
                sql.push(')');
            }
        }
        Ok(())
    }
}
impl BitAnd for Filter {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        self.and(rhs)
    }
}
impl BitOr for Filter {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        self.or(rhs)
    }
}
impl<V: Into<Value>> From<(&str, V)> for Filter {
    fn from((c, v): (&str, V)) -> Self {
        Self::eq(c, v)
    }
}

pub trait IntoFilters {
    fn into_filters(self) -> Filter;
}
impl IntoFilters for Filter {
    fn into_filters(self) -> Filter {
        self
    }
}
impl IntoFilters for Vec<Filter> {
    fn into_filters(self) -> Filter {
        self.into_iter().reduce(Filter::and).unwrap_or(Filter::All)
    }
}
impl IntoFilters for &[Filter] {
    fn into_filters(self) -> Filter {
        self.to_vec().into_filters()
    }
}
impl<const N: usize> IntoFilters for &[Filter; N] {
    fn into_filters(self) -> Filter {
        self.as_slice().into_filters()
    }
}
impl<const N: usize> IntoFilters for [Filter; N] {
    fn into_filters(self) -> Filter {
        self.into_iter().collect::<Vec<_>>().into_filters()
    }
}
macro_rules! filter_tuples { ($($T:ident:$i:tt),+) => { impl<$($T:IntoFilters),+> IntoFilters for ($($T,)+) { fn into_filters(self)->Filter { let filters=vec![$(self.$i.into_filters()),+].into_iter(); filters.reduce(Filter::and).unwrap_or(Filter::All) } } }; }
filter_tuples!(A:0,B:1);
filter_tuples!(A:0,B:1,C:2);
filter_tuples!(A:0,B:1,C:2,D:3);
filter_tuples!(A:0,B:1,C:2,D:3,E:4);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10);
filter_tuples!(A:0,B:1,C:2,D:3,E:4,F:5,G:6,H:7,I:8,J:9,K:10,L:11);
