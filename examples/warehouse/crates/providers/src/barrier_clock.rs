use std::sync::{
    Barrier,
    atomic::{AtomicUsize, Ordering},
};

use super::Clock;

/// Holds the first group of callers together and is meant for tests.
pub struct BarrierClock {
    barrier: Barrier,
    calls: AtomicUsize,
    parties: usize,
    time: i64,
}

impl BarrierClock {
    /// Holds the first `parties` calls; later calls return the fixed time without waiting.
    pub fn new(parties: usize, time: i64) -> BarrierClock {
        Self {
            barrier: Barrier::new(parties),
            calls: AtomicUsize::new(0),
            parties,
            time,
        }
    }
}

impl Clock for BarrierClock {
    fn now_ms(&self) -> i64 {
        if self.calls.fetch_add(1, Ordering::SeqCst) < self.parties {
            self.barrier.wait();
        }
        self.time
    }
}
