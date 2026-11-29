use std::fmt;

use actadb::StoreError;

/// A failure to open the warehouse event store.
#[derive(Debug)]
pub struct OpenError {
    source: StoreError,
}

impl OpenError {
    /// Wraps a failed store open; does not change the store error.
    pub(crate) fn new(source: StoreError) -> Self {
        Self { source }
    }
}

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "warehouse open failed: {}", self.source)
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
