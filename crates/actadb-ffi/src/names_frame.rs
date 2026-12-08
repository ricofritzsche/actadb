use crate::failure::Failure;
use crate::frame_reader::FrameReader;

/// Reads the event type names of a query: one text field per name. An empty frame is a query
/// without names, which the store rejects.
pub(crate) fn read_names(frame: &[u8]) -> Result<Vec<String>, Failure> {
    let mut reader = FrameReader::new(frame);
    let mut names = Vec::new();
    while !reader.is_at_end() {
        names.push(reader.text()?);
    }
    Ok(names)
}
