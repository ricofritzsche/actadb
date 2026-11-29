use super::AdjustmentReason;

pub struct AdjustStock {
    pub sku: String,
    pub counted_quantity: u32,
    pub reason: AdjustmentReason,
}
