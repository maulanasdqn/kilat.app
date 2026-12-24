use uuid::Uuid;

use super::*;

#[test]
fn select_next_delay_bucket() {
    assert_eq!(find_delay_seconds(1.0), 5);
    assert_eq!(find_delay_seconds(5.0), 5);
    assert_eq!(find_delay_seconds(31.0), 120);
    assert_eq!(find_delay_seconds(600.0), 600);
    assert_eq!(find_delay_seconds(90_000.0), 3600);
}

#[test]
fn encode_body_run_time() {
    let job_id = Uuid::new_v4();
    let message = JobMessage {
        job_id,
        run_at: Some(1_700_000_000.5),
    };
    assert_eq!(read_body(build_body(message).as_bytes()), Some(message));
    let plain = JobMessage {
        job_id,
        run_at: None,
    };
    assert_eq!(read_body(job_id.to_string().as_bytes()), Some(plain));
    assert_eq!(read_body(b"not a job"), None);
}

#[test]
fn to_priority_in_range() {
    assert_eq!(to_priority(-3), 0);
    assert_eq!(to_priority(5), 5);
    assert_eq!(to_priority(42), MAX_PRIORITY);
}
