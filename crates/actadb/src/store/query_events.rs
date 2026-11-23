use super::read_selection::read_selection;
use crate::{EventStore, Query, Selection, StoreError};

impl EventStore {
    /// Reads matching records and their context in one transaction without changing data.
    pub fn query(&self, query: &Query) -> Result<Selection, StoreError> {
        if query.is_empty() {
            return Err(StoreError::EmptyQuery);
        }
        read_selection(&self.database, query, 0)
    }
}
