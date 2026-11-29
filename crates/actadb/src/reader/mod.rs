mod event_reader;

pub use event_reader::EventReader;

#[cfg(test)]
mod tests_beside_store;
#[cfg(test)]
mod tests_event_reader;
