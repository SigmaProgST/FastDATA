//! Heterogeneous operations executed as one atomic block.
mod error;
mod query;
mod queue;
mod run;

pub use error::CascadeError;
pub use query::{Query, QueryResult};
pub use queue::QueryCascade;
