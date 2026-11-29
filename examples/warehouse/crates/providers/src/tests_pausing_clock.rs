use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
};

use super::{Clock, PausingClock};

#[test]
fn caller_gets_the_time_only_after_it_was_released() {
    let clock = PausingClock::new(1000);
    let returned = AtomicBool::new(false);
    thread::scope(|scope| {
        let caller = scope.spawn(|| {
            let time = clock.now_ms();
            returned.store(true, Ordering::SeqCst);
            time
        });
        clock.wait_for_caller();
        assert!(!returned.load(Ordering::SeqCst));
        clock.release_caller();
        assert_eq!(caller.join().unwrap(), 1000);
        assert!(returned.load(Ordering::SeqCst));
    });
}

#[test]
fn second_call_of_the_same_caller_is_held_again() {
    let clock = PausingClock::new(1000);
    let calls = clock.clone();
    thread::scope(|scope| {
        let caller = scope.spawn(move || [calls.now_ms(), calls.now_ms()]);
        clock.wait_for_caller();
        clock.release_caller();
        clock.wait_for_caller();
        clock.release_caller();
        assert_eq!(caller.join().unwrap(), [1000, 1000]);
    });
}
