#![forbid(unsafe_code)]

mod barrier_clock;
mod clock;
mod fixed_clock;
mod identifier_source;
mod pausing_clock;
mod sequence_source;
mod system_clock;
mod uuid_source;

pub use barrier_clock::BarrierClock;
pub use clock::Clock;
pub use fixed_clock::FixedClock;
pub use identifier_source::IdentifierSource;
pub use pausing_clock::PausingClock;
pub use sequence_source::SequenceSource;
pub use system_clock::SystemClock;
pub use uuid_source::UuidSource;

#[cfg(test)]
mod tests_barrier_clock;
#[cfg(test)]
mod tests_clock;
#[cfg(test)]
mod tests_identifier_source;
#[cfg(test)]
mod tests_pausing_clock;
