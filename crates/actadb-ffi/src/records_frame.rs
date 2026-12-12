use actadb::{EventRecord, StoreError};

use crate::failure::Failure;

/// Writes records for the caller: per record its position as 8 bytes, its recorded time as
/// 8 bytes, a field with its type and a field with its payload, all numbers little-endian.
pub(crate) fn write_records(records: &[EventRecord]) -> Result<Vec<u8>, Failure> {
    let size: usize = records
        .iter()
        .map(|record| 24 + record.event_type.len() + record.payload.len())
        .sum();
    let mut frame = Vec::with_capacity(size);
    for record in records {
        frame.extend_from_slice(&record.position.to_le_bytes());
        frame.extend_from_slice(&record.recorded_at.to_le_bytes());
        write_field(&mut frame, record.event_type.as_bytes())?;
        write_field(&mut frame, &record.payload)?;
    }
    Ok(frame)
}

fn write_field(frame: &mut Vec<u8>, bytes: &[u8]) -> Result<(), Failure> {
    let length = u32::try_from(bytes.len()).map_err(|_| {
        Failure::Store(StoreError::Encoding(
            "a field has more bytes than a frame can carry".to_string(),
        ))
    })?;
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(bytes);
    Ok(())
}
