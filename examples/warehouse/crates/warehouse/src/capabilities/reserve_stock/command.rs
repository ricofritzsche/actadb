use std::num::NonZeroU32;

pub struct ReserveStock {
    pub sku: String,
    pub quantity: NonZeroU32,
    pub order_ref: String,
}
