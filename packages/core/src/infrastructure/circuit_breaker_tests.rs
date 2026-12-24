use super::*;

#[test]
fn start_closed() {
    let breaker = CircuitBreaker::new("test", 3, Duration::from_secs(30));
    assert_eq!(breaker.state(), CircuitState::Closed);
    assert!(breaker.is_call_permitted());
}

#[test]
fn record_opens_after_threshold() {
    let breaker = CircuitBreaker::new("test", 3, Duration::from_secs(30));
    breaker.record_failure();
    breaker.record_failure();
    assert_eq!(breaker.state(), CircuitState::Closed);

    breaker.record_failure();
    assert_eq!(breaker.state(), CircuitState::Open);
    assert!(!breaker.is_call_permitted());
}

#[test]
fn record_success_closes() {
    let breaker = CircuitBreaker::new("test", 3, Duration::from_secs(30));
    breaker.record_failure();
    breaker.record_failure();
    breaker.record_success();

    breaker.record_failure();
    assert_eq!(breaker.state(), CircuitState::Closed);
}

#[test]
fn wait_for_half_open() {
    let breaker = CircuitBreaker::new("test", 2, Duration::from_secs(0));
    breaker.record_failure();
    breaker.record_failure();

    assert_eq!(breaker.state(), CircuitState::HalfOpen);
    assert!(breaker.is_call_permitted());
}

#[test]
fn record_closes_half_open() {
    let breaker = CircuitBreaker::new("test", 2, Duration::from_secs(0));
    breaker.record_failure();
    breaker.record_failure();

    assert_eq!(breaker.state(), CircuitState::HalfOpen);
    breaker.record_success();
    breaker.record_success();

    assert_eq!(breaker.state(), CircuitState::Closed);
}

#[test]
fn record_reopens_half_open() {
    let breaker = CircuitBreaker::new("test", 2, Duration::from_secs(0));
    breaker.record_failure();
    breaker.record_failure();

    assert_eq!(breaker.state(), CircuitState::HalfOpen);
    breaker.record_failure();

    let breaker_long = CircuitBreaker::new("test2", 2, Duration::from_mins(1));
    breaker_long.record_failure();
    breaker_long.record_failure();
    assert_eq!(breaker_long.state(), CircuitState::Open);

    breaker_long
        .last_failure_epoch
        .store(get_epoch_secs() - 61, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(breaker_long.state(), CircuitState::HalfOpen);

    breaker_long.record_failure();
    assert_eq!(breaker_long.state(), CircuitState::Open);
}
