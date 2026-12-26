use std::time::{Duration, Instant};

use super::*;

const MINUTE: Duration = Duration::from_secs(60);

#[test]
fn take_blocks_after_limit() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    assert!(window.try_take_at("a", 2, now));
    assert!(window.try_take_at("a", 2, now));
    assert!(!window.try_take_at("a", 2, now));
    assert!(window.try_take_at("b", 2, now));
}

#[test]
fn take_opens_after_window() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    assert!(window.try_take_at("a", 1, now));
    assert!(!window.try_take_at("a", 1, now));
    assert!(window.try_take_at("a", 1, now + MINUTE));
}

#[test]
fn find_usage_count_reset() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    window.try_take_at("a", 5, now);
    let usage = window.find_usage_at("a", now + Duration::from_secs(20));
    assert_eq!(usage.count, 1);
    assert_eq!(usage.reset_after, Duration::from_secs(40));
    assert_eq!(window.find_usage_at("b", now).count, 0);
}

#[test]
fn delete_usage_of_key() {
    let window = RateWindow::new(Duration::from_secs(60));
    assert!(window.try_take("a", 1) && window.try_take("b", 1));
    window.delete_usage("a");
    assert!(window.try_take("a", 1));
    assert!(!window.try_take("b", 1));
}
