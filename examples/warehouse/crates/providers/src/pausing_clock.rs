use std::sync::{Arc, Condvar, Mutex, PoisonError};

use super::Clock;

/// Holds every caller until the test lets it continue and is meant for tests.
#[derive(Clone)]
pub struct PausingClock {
    /// How many callers wait for the time, and how many may continue.
    callers: Arc<(Mutex<(usize, usize)>, Condvar)>,
    time: i64,
}

impl PausingClock {
    /// Creates a clock that holds every call and then returns the fixed time.
    pub fn new(time: i64) -> PausingClock {
        Self {
            callers: Arc::new((Mutex::new((0, 0)), Condvar::new())),
            time,
        }
    }

    /// Blocks until a caller waits for the time; does not let it continue.
    pub fn wait_for_caller(&self) {
        let (callers, changed) = &*self.callers;
        let mut callers = callers.lock().unwrap_or_else(PoisonError::into_inner);
        while callers.0 == 0 {
            callers = changed
                .wait(callers)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Lets one waiting caller continue; blocks until a caller waits.
    pub fn release_caller(&self) {
        let (callers, changed) = &*self.callers;
        let mut callers = callers.lock().unwrap_or_else(PoisonError::into_inner);
        while callers.0 == 0 {
            callers = changed
                .wait(callers)
                .unwrap_or_else(PoisonError::into_inner);
        }
        callers.0 -= 1;
        callers.1 += 1;
        changed.notify_all();
    }
}

impl Clock for PausingClock {
    fn now_ms(&self) -> i64 {
        let (callers, changed) = &*self.callers;
        let mut callers = callers.lock().unwrap_or_else(PoisonError::into_inner);
        callers.0 += 1;
        changed.notify_all();
        while callers.1 == 0 {
            callers = changed
                .wait(callers)
                .unwrap_or_else(PoisonError::into_inner);
        }
        callers.1 -= 1;
        self.time
    }
}
