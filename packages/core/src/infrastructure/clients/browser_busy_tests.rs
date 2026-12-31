use std::time::Duration;

use reqwest::StatusCode;

use super::find_busy_pause;

#[test]
fn find_pause_when_busy() {
    let pause = find_busy_pause(StatusCode::SERVICE_UNAVAILABLE, Some("5"));
    assert_eq!(pause, Some(Duration::from_secs(5)));
}

#[test]
fn find_capped_long_pause() {
    let pause = find_busy_pause(StatusCode::SERVICE_UNAVAILABLE, Some("600"));
    assert_eq!(pause, Some(Duration::from_secs(30)));
}

#[test]
fn find_nothing_without_header() {
    assert_eq!(find_busy_pause(StatusCode::SERVICE_UNAVAILABLE, None), None);
    assert_eq!(
        find_busy_pause(StatusCode::SERVICE_UNAVAILABLE, Some("soon")),
        None
    );
}

#[test]
fn find_nothing_for_faults() {
    assert_eq!(find_busy_pause(StatusCode::BAD_GATEWAY, Some("5")), None);
    assert_eq!(find_busy_pause(StatusCode::OK, Some("5")), None);
}
