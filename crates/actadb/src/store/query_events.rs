use redb::ReadableDatabase;

use super::read_by_type::positions_after;
use super::read_records::{last_position, read_records_at};
use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use crate::{ContextToken, EventStore, Query, Selection, StoreError};

impl EventStore {
    /// Reads matching records and their context in one transaction without changing data.
    pub fn query(&self, query: &Query) -> Result<Selection, StoreError> {
        if query.is_empty() {
            return Err(StoreError::EmptyQuery);
        }
        let transaction = self.database.begin_read().map_err(StoreError::storage)?;
        let table = transaction
            .open_table(RECORDS)
            .map_err(StoreError::storage)?;
        let position = last_position(&table)?;
        let type_index = transaction
            .open_table(TYPE_INDEX)
            .map_err(StoreError::storage)?;
        let positions = positions_after(&type_index, query, 0)?;
        let records = read_records_at(&table, &positions)?;
        Ok(Selection {
            records,
            token: ContextToken::new(query.clone(), position),
        })
    }
}
