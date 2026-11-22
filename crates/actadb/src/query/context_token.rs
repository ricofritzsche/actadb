use std::fmt;

use super::Query;

/// An opaque query context consumed by a single conditional append.
pub struct ContextToken {
    query: Query,
    position: u64,
}

impl fmt::Debug for ContextToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ContextToken { .. }")
    }
}

impl ContextToken {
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
