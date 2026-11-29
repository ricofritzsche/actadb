use std::fmt;

/// An encoding or storage failure, or an invalid store request.
#[derive(Debug)]
pub enum StoreError {
    Encoding(String),
    Storage(String),
    EmptyQuery,
    NoEvents,
}

impl StoreError {
    pub(crate) fn storage(error: impl fmt::Display) -> Self {
        Self::Storage(error.to_string())
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encoding(message) => write!(formatter, "record encoding failed: {message}"),
            Self::Storage(message) => write!(formatter, "record storage failed: {message}"),
            Self::EmptyQuery => formatter.write_str("query has no event types"),
            Self::NoEvents => formatter.write_str("append has no events"),
        }
    }
}

impl std::error::Error for StoreError {}
