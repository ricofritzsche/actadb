use std::num::NonZeroU32;

pub struct ReceiveGoods {
    pub sku: String,
    pub quantity: NonZeroU32,
    pub reference: String,
}
