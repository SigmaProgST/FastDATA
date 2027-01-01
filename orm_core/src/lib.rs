pub mod ast;
pub mod comparator;
mod files;
mod from_value;
mod macros;
mod model;
mod snapshot;
pub mod sqlite;
mod value;

pub use from_value::{FromValue, RowReader};
pub use model::Model;
pub use sqlite::cascade::{CascadeError, Query, QueryCascade, QueryResult};
pub use sqlite::db::{Database, Tx};
pub use sqlite::query::{Objects, QuerySet, Source};
pub use sqlite::{db, migrate, Filter};
pub use value::{Row, Value};

pub use ast::*;

/// Crate-wide result alias using a boxed dynamic error.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub use orm_macros::Model; // el derive y el trait comparten nombre

/// Collects table schemas for the listed model types (analogous to `INSTALLED_APPS`, since Rust does not discover models at runtime).
/// - `$m`: Comma-separated list of types implementing `Model` (optional trailing comma allowed).
/// - Returns: `Vec<Table>` (schema definitions in the order given).
/// - Panics/Errors: None.
///
/// ```ignore
/// # use crate::{Model, models};
/// # fn example<A: B: Model Model,>() {
/// let _schemas = models![A, B];
/// # }
/// ```
#[macro_export]
macro_rules! models {
    ($($m:ty),* $(,)?) => { vec![$(<$m as $crate::Model>::schema()),*] };
}