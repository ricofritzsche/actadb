use super::{Clock, FixedClock, SystemClock};

#[test]
fn fixed_clock_returns_1000() {
    assert_eq!(FixedClock(1000).now_ms(), 1000);
}

#[test]
fn system_clock_returns_time_after_1700000000000() {
    assert!(SystemClock.now_ms() > 1_700_000_000_000);
}
