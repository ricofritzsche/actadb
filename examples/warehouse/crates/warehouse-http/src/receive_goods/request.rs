use std::num::NonZeroU32;

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct ReceiveGoodsRequest {
    pub sku: String,
    pub quantity: NonZeroU32,
    pub reference: String,
}
