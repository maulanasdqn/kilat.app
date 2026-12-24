use super::Worker;

#[test]
fn backoff_delay_increases() {
    assert!((Worker::get_backoff_secs(0) - 5.0).abs() < f64::EPSILON);
    assert!((Worker::get_backoff_secs(1) - 30.0).abs() < f64::EPSILON);
    assert!((Worker::get_backoff_secs(2) - 120.0).abs() < f64::EPSILON);
    assert!((Worker::get_backoff_secs(3) - 300.0).abs() < f64::EPSILON);
    assert!((Worker::get_backoff_secs(10) - 300.0).abs() < f64::EPSILON);
}
