pub mod ast;
pub mod config;
pub mod comparator;
pub mod discover;
pub use discover::discover_models;
mod files;
mod from_value;
mod macros;
mod model;
mod snapshot;
pub mod sqlite;
mod value;
mod values;
pub mod prelude;
pub use values::IntoValues;
pub use config::Config;

pub use from_value::{FromValue, RowReader};
pub use model::Model;
pub use sqlite::db::{Database, Tx};
pub use sqlite::query::{Objects, Source};
pub use sqlite::{db, migrate, Filter};
pub use sqlite::filter::{Q, IntoFilters};
pub use sqlite::query::{Condition, Query};
pub use value::{Row, Value};

pub use ast::*;

/// Crate-wide result alias using a boxed dynamic error.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub use fastdata_macros::Model; // el derive y el trait comparten nombre

/// Collects schemas for model types. This is a low-level compatibility helper;
/// normal migration generation can pass model types directly to
/// [`make_migrations!`](crate::make_migrations), without calling `models!`.
/// - `$m`: Comma-separated list of types implementing `Model`.
/// - Returns: `Vec<Table>` (schema definitions in the order given).
/// - Panics/Errors: None.
///
/// ```ignore
/// # use fastdata::{Model, models};
/// # #[derive(Model)] struct User { id: i64 }
/// let _schemas = models![User];
/// ```
#[macro_export]
macro_rules! models {
    ($($m:ty),* $(,)?) => { vec![$(<$m as $crate::Model>::schema()),*] };
}

/// No longer needed: the CLI now reads the models from the `[models]` paths.
#[deprecated(note = "el CLI detecta los modelos automáticamente")]
/// Exports model schemas as the CLI's intermediate `fastdata.schema.json` file.
pub fn export_schema(models: &[Table], project: impl AsRef<std::path::Path>) -> Result<()> {
    Config::require()?;
    let project=project.as_ref(); std::fs::create_dir_all(project)?;
    let tmp=project.join(".fastdata.schema.json.tmp");
    std::fs::write(&tmp,serde_json::to_vec_pretty(models)?)?;
    std::fs::rename(tmp,project.join("fastdata.schema.json"))?; Ok(())
}
