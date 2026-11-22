use crate::{EventRecord, StoreError};

pub(crate) fn encode_record(record: &EventRecord) -> Result<Vec<u8>, StoreError> {
    postcard::to_allocvec(record).map_err(|error| StoreError::Encoding(error.to_string()))
}

pub(crate) fn decode_record(bytes: &[u8]) -> Result<EventRecord, StoreError> {
    postcard::from_bytes(bytes).map_err(|error| StoreError::Encoding(error.to_string()))
}
