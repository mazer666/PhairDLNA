use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use phairdlna_core::scheduler::{
    ClassLimits, Priority, Scheduler, SchedulerLimits, SchedulerOptions,
};

#[test]
fn scheduler_shutdown_timeout_bounds_blocked_worker() {
    let scheduler = Scheduler::new(SchedulerOptions {
        limits: SchedulerLimits {
            workers: 1,
            background: ClassLimits::new(1, 2),
            ..SchedulerLimits::default()
        },
        ..SchedulerOptions::default()
    })
    .expect("the bounds are usable");

    let running = Arc::new(AtomicBool::new(false));
    let running_clone = Arc::clone(&running);

    // Submit a task simulating a hung mount (long sleep)
    scheduler
        .submit(Priority::Background, move || {
            running_clone.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(10));
        })
        .expect("submit task");

    // Wait until the worker starts running
    let start = Instant::now();
    while !running.load(Ordering::SeqCst) && start.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(running.load(Ordering::SeqCst));

    // Shutdown with 100ms timeout budget
    let shutdown_start = Instant::now();
    let clean = scheduler.shutdown_timeout(Duration::from_millis(100));
    let elapsed = shutdown_start.elapsed();

    // Verify bounded exit: timed out cleanly without waiting 10s
    assert!(!clean, "shutdown should have timed out due to blocked task");
    assert!(
        elapsed < Duration::from_millis(600),
        "shutdown hung too long: {:?}",
        elapsed
    );
}
