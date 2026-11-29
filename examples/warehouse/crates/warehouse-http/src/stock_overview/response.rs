use serde::Serialize;
use warehouse::capabilities::stock_overview::StockLevels;

use super::item::StockLevelItem;

#[derive(Serialize)]
pub(crate) struct StockLevelsResponse {
    pub items: Vec<StockLevelItem>,
}

impl From<StockLevels> for StockLevelsResponse {
    /// Translates stock levels in their given order; does not compute quantities or sort items.
    fn from(levels: StockLevels) -> Self {
        Self {
            items: levels
                .items
                .into_iter()
                .map(|item| StockLevelItem {
                    sku: item.sku,
                    on_hand: item.on_hand,
                    reserved: item.reserved,
                    available: item.available,
                })
                .collect(),
        }
    }
}
