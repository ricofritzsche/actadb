use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct StockLedgerParameters {
    pub sku: String,
}
