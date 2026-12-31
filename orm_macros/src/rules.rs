//! Reglas del esquema. No leen sintaxis ni generan código.
use crate::column::{ColumnSpec, Kind};

pub fn validate(columns: &[ColumnSpec]) -> syn::Result<()> {
    columns.iter().try_for_each(validate_column)?;
    single_pk(columns)
}

fn validate_column(c: &ColumnSpec) -> syn::Result<()> {
    let fail = |msg| Err(syn::Error::new(c.span, msg));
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

fn single_pk(columns: &[ColumnSpec]) -> syn::Result<()> {
    match columns.iter().filter(|c| c.is_pk).nth(1) {
        Some(c) => Err(syn::Error::new(c.span, "pk compuesta no soportada")),
        None => Ok(()),
    }
}
