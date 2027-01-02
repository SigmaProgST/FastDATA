//! Schema validation rules. They do not parse syntax or generate code.
use crate::column::{ColumnSpec, Kind};

/// Validates all column-level and table-level schema rules for a model.
/// - `columns`: Slice of parsed column specifications to validate.
/// - Returns: `syn::Result<()>` (unit if all rules pass).
/// - Panics/Errors: Returns `Err` if any column violates a constraint or if more than one primary key is declared.
///
/// ```ignore
/// # use crate::{column::ColumnSpec, rules::validate};
/// let columns: Vec<ColumnSpec> = Vec::new();
/// assert!(validate(&columns).is_ok());
/// ```
pub fn validate(columns: &[ColumnSpec]) -> syn::Result<()> {
    columns.iter().try_for_each(validate_column)?;
    single_pk(columns)
}

/// Checks primary-key and autoincrement constraints for a single column specification.
/// - `c`: Column specification to validate.
/// - Returns: `syn::Result<()>` (unit if the column is valid).
/// - Panics/Errors: Returns `Err` if a primary key is nullable, or if `autoincrement` is used on a non-integer or non-primary-key column.
fn validate_column(c: &ColumnSpec) -> syn::Result<()> {
    let fail = |msg| Err(syn::Error::new(c.span, msg));
    // A field with one of these names would clash with a generated method.
    const RESERVED: [&str; 11] = [
        "all",
        "create",
        "insert",
        "delete",
        "query",
        "order_by_asc",
        "order_by_desc",
        "limit",
        "schema",
        "to_values",
        "from_row",
    ];
    if RESERVED.contains(&c.name.as_str()) {
        return fail("nombre de campo reservado por FastDATA");
    }
    if c.is_pk && c.is_nullable {
        return fail("una pk no puede ser Option");
    }
    if c.autoincrement && c.kind != Kind::Int {
        return fail("autoincrement requiere un entero");
    }
    if c.autoincrement && !c.is_pk {
        return fail("autoincrement requiere #[pk]");
    }
    Ok(())
}

/// Ensures at most one column in the table is marked as a primary key.
/// - `columns`: Slice of column specifications to inspect.
/// - Returns: `syn::Result<()>` (unit if zero or one primary key is found).
/// - Panics/Errors: Returns `Err` if a second `#[pk]` column is present (composite primary keys are not supported).
fn single_pk(columns: &[ColumnSpec]) -> syn::Result<()> {
    match columns.iter().filter(|c| c.is_pk).nth(1) {
        Some(c) => Err(syn::Error::new(c.span, "pk compuesta no soportada")),
        None => Ok(()),
    }
}
