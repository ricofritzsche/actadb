use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct GoodsReceiptResponse {
    pub result: &'static str,
}
