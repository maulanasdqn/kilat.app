use std::time::{Duration, Instant};

use super::*;

const MINUTE: Duration = Duration::from_secs(60);

#[test]
fn window_blocks_after_the_limit() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    assert!(window.try_take_at("a", 2, now));
    assert!(window.try_take_at("a", 2, now));
    assert!(!window.try_take_at("a", 2, now));
    assert!(window.try_take_at("b", 2, now));
}

#[test]
fn window_opens_again_after_its_length() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    assert!(window.try_take_at("a", 1, now));
    assert!(!window.try_take_at("a", 1, now));
    assert!(window.try_take_at("a", 1, now + MINUTE));
}

#[test]
fn usage_reports_count_and_reset() {
    let window = RateWindow::new(MINUTE);
    let now = Instant::now();
    window.try_take_at("a", 5, now);
    let usage = window.find_usage_at("a", now + Duration::from_secs(20));
    assert_eq!(usage.count, 1);
    assert_eq!(usage.reset_after, Duration::from_secs(40));
    assert_eq!(window.find_usage_at("b", now).count, 0);
}
