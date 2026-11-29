mod events;
mod kept_projection;
mod process;
mod projection;
mod query;
mod stock_level;
mod stock_levels;
mod stock_overview_error;

pub(crate) use kept_projection::KeptProjection;
pub use process::process_stock_overview;
pub use query::StockOverview;
pub use stock_level::StockLevel;
pub use stock_levels::StockLevels;
pub use stock_overview_error::StockOverviewError;

#[cfg(test)]
mod tests_kept_projection;
#[cfg(test)]
mod tests_process;
#[cfg(test)]
mod tests_process_reservations;
#[cfg(test)]
mod tests_projection;
#[cfg(test)]
mod tests_projection_adjustments;
#[cfg(test)]
mod tests_projection_reservations;
