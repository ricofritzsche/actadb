use actadb::EventRecord;

use crate::payload_text::payload_text;

pub(crate) fn record_line(record: &EventRecord) -> String {
    format!(
        "{}\t{}\t{}\t{}",
        record.position,
        record.recorded_at,
        record.event_type,
        payload_text(&record.payload)
    )
}
