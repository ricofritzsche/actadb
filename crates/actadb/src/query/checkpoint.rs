use std::fmt;

use super::Query;

/// An opaque point of a read, kept by the caller for a read of the later records.
pub struct Checkpoint {
    query: Query,
    position: u64,
}

impl fmt::Debug for Checkpoint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Checkpoint { .. }")
    }
}

impl Checkpoint {
    pub(crate) fn new(query: Query, position: u64) -> Self {
        Self { query, position }
    }

    pub(crate) fn query(&self) -> &Query {
        &self.query
    }

    pub(crate) fn position(&self) -> u64 {
        self.position
    }
}
