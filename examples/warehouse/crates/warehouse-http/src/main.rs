#![forbid(unsafe_code)]

mod adjust_stock;
mod http_settings;
mod issue_goods;
mod receive_goods;
mod release_reservation;
mod reserve_stock;
mod router;
mod run;
mod settings_error;
mod shutdown_signal;
mod start_failure;
mod stock_ledger;
mod stock_overview;

pub use run::run as main;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests_adjust_stock;
#[cfg(test)]
mod tests_issue_goods;
#[cfg(test)]
mod tests_receive_goods;
#[cfg(test)]
mod tests_release_reservation;
#[cfg(test)]
mod tests_reserve_stock;
#[cfg(test)]
mod tests_router;
#[cfg(test)]
mod tests_settings;
#[cfg(test)]
mod tests_stock_ledger;
#[cfg(test)]
mod tests_stock_overview;
