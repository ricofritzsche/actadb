use std::{
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use super::{BarrierClock, Clock};

#[test]
fn first_call_waits_for_second_and_third_returns_at_once() {
    let clock = Arc::new(BarrierClock::new(2, 1000));
    let (started_tx, started_rx) = mpsc::channel();
    let (finished_tx, finished_rx) = mpsc::channel();
    let other_clock = Arc::clone(&clock);
    let other = thread::spawn(move || {
        started_tx.send(()).unwrap();
        let time = other_clock.now_ms();
        finished_tx.send(time).unwrap();
        time
    });
    started_rx.recv().unwrap();
    assert_eq!(
        finished_rx.recv_timeout(Duration::from_millis(200)),
        Err(mpsc::RecvTimeoutError::Timeout)
    );
    assert!(!other.is_finished());
    assert_eq!(clock.now_ms(), 1000);
    assert_eq!(other.join().unwrap(), 1000);
    assert_eq!(finished_rx.recv().unwrap(), 1000);
    let started = Instant::now();
    assert_eq!(clock.now_ms(), 1000);
    assert!(started.elapsed() < Duration::from_millis(200));
}
