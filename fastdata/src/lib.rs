pub mod ast;
pub mod comparator;
pub mod config;
pub mod discover;
pub use discover::discover_models;
mod files;
mod from_value;
mod macros;
mod model;
pub mod prelude;
mod snapshot;
pub mod sqlite;
mod value;
mod values;
pub use config::Config;
pub use values::IntoValues;

pub use from_value::{FromValue, RowReader};
pub use model::Model;
pub use sqlite::db::{Database, Tx};
pub use sqlite::filter::{IntoFilters, Q};
pub use sqlite::query::{Condition, Query};
pub use sqlite::query::{Objects, Source};
pub use sqlite::{Filter, db, migrate};
pub use value::{Row, Value};

pub use ast::*;

/// Crate-wide result alias using a boxed dynamic error.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub use fastdata_macros::Model; // el derive y el trait comparten nombre

/// Support for `#[derive(Model)]`; not part of the public API.
#[doc(hidden)]
pub fn __insert_returning<'a, M: Model>(values: impl IntoValues<'a>) -> Result<M> {
    sqlite::pool::write(|db| db.insert_returning::<M>(values))
}
