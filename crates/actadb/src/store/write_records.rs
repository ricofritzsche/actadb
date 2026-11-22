use redb::Table;

use super::read_records::last_position;
use crate::record::encoding::encode_record;
use crate::{Event, EventRecord, StoreError};

pub(crate) fn write_records(
    table: &mut Table<'_, u64, &'static [u8]>,
    type_index: &mut Table<'_, (&'static str, u64), ()>,
    events: Vec<Event>,
    recorded_at: i64,
) -> Result<(u64, u64), StoreError> {
    let mut position = last_position(table)?;
    let first_position = position
        .checked_add(1)
        .ok_or_else(|| StoreError::Storage("record position exhausted".into()))?;
    for event in events {
        position = position
            .checked_add(1)
            .ok_or_else(|| StoreError::Storage("record position exhausted".into()))?;
        let record = EventRecord {
            position,
            recorded_at,
            event_type: event.event_type,
            payload: event.payload,
        };
        let bytes = encode_record(&record)?;
        table
            .insert(position, bytes.as_slice())
            .map_err(StoreError::storage)?;
        type_index
            .insert((record.event_type.as_str(), position), ())
            .map_err(StoreError::storage)?;
    }
    Ok((first_position, position))
}
