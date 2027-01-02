//! Helper macros.

/// Builds the column/value list for `insert` and `update`.
///
/// ```
/// let values = fastdata::set! { "nombre" => "Juan", "edad" => 25 };
/// assert_eq!(values.len(), 2);
/// ```
#[macro_export]
macro_rules! set {
    ($($column:expr => $value:expr),+ $(,)?) => {
        ::std::vec![$(($column, $crate::Value::from($value))),+]
    };
}

/// Generates migrations for model types through the `Database` engine.
/// - `$model`: Model types; `in $dir;`: Optional folder. Without it, the folder set in `fastdata.toml`.
/// - Returns: The same as `make_migrations`.
/// - Panics/Errors: Returns `Err` as `make_migrations` does.
///
/// ```no_run
/// use fastdata::prelude::*;
/// # #[derive(Model)]
/// # struct User { #[pk] id: i64 }
/// # fn main() -> fastdata::Result<()> {
/// make_migrations!(User)?;
/// # Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! make_migrations {
    (in $dir:expr; $($model:ty),+ $(,)?) => {
        $crate::Database::make_migrations(
            &[$(<$model as $crate::Model>::schema()),+],
            $dir,
        )
    };
    ($($model:ty),+ $(,)?) => {
        $crate::Database::make_project_migrations(&[$(<$model as $crate::Model>::schema()),+])
    };
}

/// Applies migrations, using the folder set in `fastdata.toml` when none is given.
/// - `$db`: A `Database`; `$dir`: Optional project folder.
/// - Returns: The same as `Database::migrate`.
/// - Panics/Errors: Returns `Err` as `Database::migrate` does.
///
/// ```no_run
/// # fn main() -> fastdata::Result<()> {
/// let mut db = fastdata::Database::open_in_memory()?;
/// fastdata::migrate!(db)?;
/// # Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! migrate {
    ($db:expr) => {
        $db.migrate_project()
    };
    ($db:expr, $dir:expr) => {
        $db.migrate($dir)
    };
}
