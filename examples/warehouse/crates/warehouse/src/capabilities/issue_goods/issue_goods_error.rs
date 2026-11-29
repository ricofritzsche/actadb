use std::fmt;

use actadb::StoreError;

#[derive(Debug)]
pub enum IssueGoodsError {
    Store(StoreError),
    Payload(String),
    StoredPayload { position: u64, message: String },
    UnexpectedEventType { position: u64, event_type: String },
}

impl fmt::Display for IssueGoodsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => write!(formatter, "goods issue storage failed: {error}"),
            Self::Payload(message) => {
                write!(formatter, "goods issue payload encoding failed: {message}")
            }
            Self::StoredPayload { position, message } => write!(
                formatter,
                "goods issue payload at position {position} cannot be decoded: {message}"
            ),
            Self::UnexpectedEventType {
                position,
                event_type,
            } => write!(
                formatter,
                "goods issue event at position {position} has unexpected type {event_type}"
            ),
        }
    }
}

impl std::error::Error for IssueGoodsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}
