#![forbid(unsafe_code)]

pub mod capabilities;
mod open_error;
mod warehouse;

pub use open_error::OpenError;
pub use warehouse::Warehouse;

#[cfg(test)]
mod tests_reservation_race;
#[cfg(test)]
mod tests_shortage_race;
#[cfg(test)]
mod tests_warehouse;
