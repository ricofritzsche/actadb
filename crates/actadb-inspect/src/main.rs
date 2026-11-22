#![forbid(unsafe_code)]

mod payload_text;
mod record_line;
mod run;

pub use run::run as main;

#[cfg(test)]
mod tests_record_line;
