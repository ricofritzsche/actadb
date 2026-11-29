pub trait Clock: Send + Sync {
    /// Returns milliseconds since the Unix epoch; does not set recorded event time.
    fn now_ms(&self) -> i64;
}
