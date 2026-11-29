use std::fmt;

use actadb::StoreError;

#[derive(Debug)]
pub enum ReceiveGoodsError {
    Payload(String),
    Store(StoreError),
    ConflictWithoutToken,
}

impl fmt::Display for ReceiveGoodsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Payload(message) => write!(
                formatter,
                "goods receipt payload encoding failed: {message}"
            ),
            Self::Store(error) => write!(formatter, "goods receipt storage failed: {error}"),
            Self::ConflictWithoutToken => {
                formatter.write_str("goods receipt append conflicted without a token")
            }
        }
    }
}

impl std::error::Error for ReceiveGoodsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}
