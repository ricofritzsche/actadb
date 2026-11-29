#[expect(
    clippy::module_inception,
    reason = "the main file of a folder carries the folder name"
)]
mod adjust_stock;
mod adjust_stock_error;
mod adjustment_reason;
mod command;
mod context;
mod events;
mod kept_context;
mod process;
mod stock_adjustment;

pub use adjust_stock_error::AdjustStockError;
pub use adjustment_reason::AdjustmentReason;
pub use command::AdjustStock;
pub(crate) use kept_context::KeptContext;
pub use process::process_adjust_stock;
pub use stock_adjustment::StockAdjustment;

#[cfg(test)]
mod tests_calculation;
#[cfg(test)]
mod tests_conflict;
#[cfg(test)]
mod tests_context;
#[cfg(test)]
mod tests_kept_context;
#[cfg(test)]
mod tests_process;
#[cfg(test)]
mod tests_token;
