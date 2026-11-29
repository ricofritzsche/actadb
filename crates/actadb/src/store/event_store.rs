use std::path::Path;

use redb::{ConcurrencyMode, Database};

use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use crate::StoreError;

/// An ordered sequence of event records in a storage file.
pub struct EventStore {
    pub(super) database: Database,
}

impl EventStore {
    /// Opens or creates both tables, preserving data without migrating old stores. Other
    /// processes can read the file at the same time; a second store on it is refused.
    pub fn open(path: &Path) -> Result<EventStore, StoreError> {
        let database = Database::builder()
            .set_concurrency_mode(ConcurrencyMode::SingleWriter)
            .create(path)
            .map_err(StoreError::storage)?;
        let transaction = database.begin_write().map_err(StoreError::storage)?;
        {
            transaction
                .open_table(RECORDS)
                .map_err(StoreError::storage)?;
            transaction
                .open_table(TYPE_INDEX)
                .map_err(StoreError::storage)?;
        }
        transaction.commit().map_err(StoreError::storage)?;
        Ok(Self { database })
    }
}
