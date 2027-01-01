//! The `Model` trait: schema plus typed conversion.
use crate::{Result, Row, Table, Value};

/// A struct mapped to a table; implemented through `#[derive(Model)]`.
pub trait Model: Sized {
    /// Returns the table schema of this model.
    /// - `self`: Not required; this is an associated function.
    /// - Returns: `Table` describing name and columns.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let _table = User::schema();
    /// # Ok(())
    /// # }
    /// ```
    fn schema() -> Table;

    /// Converts this instance into column/value pairs.
    /// - `self`: Instance to read; an autoincrement key equal to `0` is omitted.
    /// - Returns: Pairs in schema order, with `None` mapped to `Value::Null`.
    /// - Panics/Errors: None.
    ///
    /// ```no_run
    /// # use orm_core::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let user = User { id: 0, name: "Ana".into() };
    /// assert_eq!(user.to_values().len(), 1);
    /// # Ok(())
    /// # }
    /// ```
    fn to_values(&self) -> Vec<(&'static str, Value)>;

    /// Builds an instance from a row ordered like the schema.
    /// - `row`: Values of every column, in schema order.
    /// - Returns: The typed instance.
    /// - Panics/Errors: Returns `Err` on a missing column or a type mismatch.
    ///
    /// ```no_run
    /// # use orm_core::Model;
    /// # #[derive(Model)]
    /// # struct User { #[pk] #[autoincrement] id: i64, name: String }
    /// # fn main() -> orm_core::Result<()> {
    /// let user = User::from_row(vec![1.into(), "Ana".into()])?;
    /// assert_eq!(user.id, 1);
    /// # Ok(())
    /// # }
    /// ```
    fn from_row(row: Row) -> Result<Self>;
}
