pub mod ast;
pub mod comparator;
mod files;
mod snapshot;
pub mod migrate;
pub mod sqlite;

pub use ast::*;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub use orm_macros::Model;

pub trait Model {
    fn schema() -> Table;
}

#[macro_export]
macro_rules! models {
    ($($m:ty),* $(,)?) => { vec![$(<$m as $crate::Model>::schema()),*] };
}
