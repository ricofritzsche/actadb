use std::fmt;

/// An encoding or storage failure, or an invalid store request.
///
/// A later version can add a variant, so a `match` outside the crate needs a `_` arm:
///
/// ```
/// use actadb::StoreError;
///
/// fn is_invalid_request(error: &StoreError) -> bool {
///     match error {
///         StoreError::EmptyQuery | StoreError::NoEvents => true,
///         _ => false,
///     }
/// }
///
/// assert!(is_invalid_request(&StoreError::NoEvents));
/// assert!(!is_invalid_request(&StoreError::Storage("disk full".into())));
/// ```
///
/// Without the `_` arm the same `match` does not compile:
///
/// ```compile_fail
/// use actadb::StoreError;
///
/// fn is_invalid_request(error: &StoreError) -> bool {
///     match error {
///         StoreError::EmptyQuery | StoreError::NoEvents => true,
///         StoreError::Encoding(_) | StoreError::Storage(_) => false,
///     }
/// }
/// ```
#[derive(Debug)]
#[non_exhaustive]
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
