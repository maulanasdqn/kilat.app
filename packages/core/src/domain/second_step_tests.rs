use super::*;

#[test]
fn use_key_for_minutes() {
    let now = Utc::now();
    let build_step = |minutes: i64| SecondStep {
        next_secret: Some("one".to_string()),
        next_secret_at: Some(now - Duration::minutes(minutes)),
        ..SecondStep::default()
    };
    assert_eq!(build_step(14).find_fresh_secret(now), Some("one"));
    assert_eq!(build_step(15).find_fresh_secret(now), None);
    let old = SecondStep {
        next_secret_at: None,
        ..build_step(1)
    };
    assert_eq!(old.find_fresh_secret(now), None);
    assert_eq!(SecondStep::default().find_fresh_secret(now), None);
}
