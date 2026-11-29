use std::fmt;

use actadb::StoreError;

#[derive(Debug)]
pub enum ReserveStockError {
    Store(StoreError),
    Payload(String),
    StoredPayload { position: u64, message: String },
    UnexpectedEventType { position: u64, event_type: String },
}

impl fmt::Display for ReserveStockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => write!(formatter, "stock reservation storage failed: {error}"),
            Self::Payload(message) => write!(
                formatter,
                "stock reservation payload encoding failed: {message}"
            ),
            Self::StoredPayload { position, message } => write!(
                formatter,
                "stock reservation payload at position {position} cannot be decoded: {message}"
            ),
            Self::UnexpectedEventType {
                position,
                event_type,
            } => write!(
                formatter,
                "stock reservation event at position {position} has unexpected type {event_type}"
            ),
        }
    }
}

impl std::error::Error for ReserveStockError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}
