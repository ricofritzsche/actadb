mod command;
mod context;
mod events;
mod kept_context;
mod process;
mod reservation_id;
#[expect(
    clippy::module_inception,
    reason = "the main file of a folder carries the folder name"
)]
mod reserve_stock;
mod reserve_stock_error;
mod stock_reservation;
mod stock_reservation_rejection;

pub use command::ReserveStock;
pub(crate) use kept_context::KeptContext;
pub use process::process_reserve_stock;
pub use reservation_id::ReservationId;
pub use reserve_stock_error::ReserveStockError;
pub use stock_reservation::StockReservation;
pub use stock_reservation_rejection::StockReservationRejection;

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
