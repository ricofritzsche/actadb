use actadb::Event;

use crate::failure::Failure;
use crate::frame_reader::FrameReader;

/// Reads the events of an append: per event one text field with its type and one field with
/// its payload. An empty frame is an append without events, which the store rejects.
pub(crate) fn read_events(frame: &[u8]) -> Result<Vec<Event>, Failure> {
    let mut reader = FrameReader::new(frame);
    let mut events = Vec::new();
    while !reader.is_at_end() {
        let event_type = reader.text()?;
        let payload = reader.field()?.to_vec();
        events.push(Event {
            event_type,
            payload,
        });
    }
    Ok(events)
}
