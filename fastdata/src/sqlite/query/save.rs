//! Insert-or-update logic behind `Objects::save`.
use crate::{ColumnType, Filter, Model, Result, Tx, Value};

/// Persists `item` by primary key inside a transaction.
/// - `tx`: Open transaction; `item`: instance to persist.
/// - Returns: Integer key or rowid (`0` for an updated non-integer key).
/// - Panics/Errors: Returns `Err` if a statement fails.
pub(crate) fn save<M: Model>(tx: &Tx, item: &M) -> Result<i64> {
    let table = M::schema();
    let values = item.to_values();
    let pk = table.columns.iter().find(|c| c.is_pk);
    let key = pk.and_then(|pk| values.iter().find(|(name, _)| *name == pk.name));

    let Some((name, value)) = key else {
        return tx.insert::<M>(values.as_slice());
    };
    let existing = tx.update::<M>(values.as_slice(), Filter::eq(name, value.clone()))? > 0;
    let rowid = if existing {
        0
    } else {
        tx.insert::<M>(values.as_slice())?
    };
    match value {
        Value::Int(id) if pk.is_some_and(|c| c.col_type == ColumnType::Int) => Ok(*id),
        _ => Ok(rowid),
    }
}
