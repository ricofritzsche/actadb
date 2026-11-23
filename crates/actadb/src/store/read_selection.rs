use redb::{Database, ReadableDatabase};

use super::read_by_type::positions_after;
use super::read_records::{last_position, read_records_at};
use super::records_table::RECORDS;
use super::type_index_table::TYPE_INDEX;
use crate::{Checkpoint, ContextToken, Query, Selection, StoreError};

/// Reads the records of `query` after `position` in one read transaction, with a token and a
/// checkpoint of that transaction; does not check the query and does not change data.
pub(super) fn read_selection(
    database: &Database,
    query: &Query,
    position: u64,
) -> Result<Selection, StoreError> {
    let transaction = database.begin_read().map_err(StoreError::storage)?;
    let table = transaction
        .open_table(RECORDS)
        .map_err(StoreError::storage)?;
    let last = last_position(&table)?;
    let type_index = transaction
        .open_table(TYPE_INDEX)
        .map_err(StoreError::storage)?;
    let positions = positions_after(&type_index, query, position)?;
    let records = read_records_at(&table, &positions)?;
    Ok(Selection {
        records,
        token: ContextToken::new(query.clone(), last),
        checkpoint: Checkpoint::new(query.clone(), last),
    })
}
