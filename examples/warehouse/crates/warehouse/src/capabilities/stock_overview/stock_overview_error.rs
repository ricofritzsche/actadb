use std::fmt;

use actadb::StoreError;

#[derive(Debug)]
pub enum StockOverviewError {
    Store(StoreError),
    Payload { position: u64, message: String },
    UnexpectedEventType { position: u64, event_type: String },
}

impl fmt::Display for StockOverviewError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Store(error) => write!(formatter, "stock overview storage failed: {error}"),
            Self::Payload { position, message } => write!(
                formatter,
                "stock overview payload at position {position} cannot be decoded: {message}"
            ),
            Self::UnexpectedEventType {
                position,
                event_type,
            } => write!(
                formatter,
                "stock overview event at position {position} has unexpected type {event_type}"
            ),
        }
    }
}

impl std::error::Error for StockOverviewError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}
