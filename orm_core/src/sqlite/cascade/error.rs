//! Error naming the failed step.
use std::fmt;

/// Failure of a cascade step; all its changes were rolled back.
#[derive(Debug)]
pub struct CascadeError {
    /// Position of the failed step, starting at 1.
    pub step: usize,
    pub operation: String,
    pub table: String,
    pub source: Box<dyn std::error::Error>,
}

impl fmt::Display for CascadeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { step, operation, table, source } = self;
        write!(f, "paso {step} ({operation} en '{table}') falló: {source}")
    }
}

impl std::error::Error for CascadeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}
