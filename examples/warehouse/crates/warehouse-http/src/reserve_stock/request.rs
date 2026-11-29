use std::num::NonZeroU32;

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReserveStockRequest {
    pub sku: String,
    pub quantity: NonZeroU32,
    pub order_ref: String,
}
