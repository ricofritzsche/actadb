use super::clock;
use super::read_by_type::exists_after;
use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use super::write_records::write_records;
use crate::{Commit, ContextToken, Event, EventStore, StoreError};

impl EventStore {
    /// Appends events atomically if the consumed context still holds; conflicts store nothing.
    pub fn append(
        &self,
        events: Vec<Event>,
        token: Option<ContextToken>,
    ) -> Result<Commit, StoreError> {
        if events.is_empty() {
            return Err(StoreError::NoEvents);
        }
        let transaction = self.database.begin_write().map_err(StoreError::storage)?;
        let (first_position, last_position) = {
            let mut table = transaction
                .open_table(RECORDS)
                .map_err(StoreError::storage)?;
            let mut type_index = transaction
                .open_table(TYPE_INDEX)
                .map_err(StoreError::storage)?;
            if let Some(token) = token
                && exists_after(&type_index, token.query(), token.position())?
            {
                return Ok(Commit::Conflict);
            }
            let recorded_at = clock::recorded_at();
            write_records(&mut table, &mut type_index, events, recorded_at)?
        };
        transaction.commit().map_err(StoreError::storage)?;
        Ok(Commit::Appended {
            first_position,
            last_position,
        })
    }
}
