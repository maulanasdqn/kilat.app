use super::*;

#[test]
fn measure_time_of_wait() {
    let now = Utc::now();
    let wait = SearchWait {
        catalog_id: Uuid::new_v4(),
        workspace_id: Uuid::new_v4(),
        person_id: Uuid::new_v4(),
        word: "coffee grinder".into(),
        country: "US,GB".into(),
        asked_at: now,
    };
    for (minutes, expected) in [
        (0, [false, false, false]),
        (1, [true, false, false]),
        (10, [true, true, false]),
        (48 * 60, [true, true, true]),
    ] {
        let now = now + Duration::minutes(minutes);
        let found = [wait.is_long(now), wait.can_send_mail(now), wait.is_old(now)];
        assert_eq!(found, expected, "{minutes}");
    }
    assert_eq!(wait.build_visit().country, "US,GB");
}
