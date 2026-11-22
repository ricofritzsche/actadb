#![forbid(unsafe_code)]

mod inspect_error;
mod payload_text;
mod record_line;
mod run;

pub use run::run as main;

#[cfg(test)]
mod tests_inspect_error;
#[cfg(test)]
mod tests_record_line;
