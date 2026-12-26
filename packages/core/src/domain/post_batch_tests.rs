use chrono::NaiveDate;

use super::*;

fn build_batch(now: DateTime<Utc>) -> PostBatch {
    let row = BatchRow::default();
    PostBatch {
        workspace_id: Uuid::nil(),
        person_id: None,
        rows: vec![row.clone(), row],
        is_open: true,
        moved_at: now,
        seen_at: None,
        weekly: None,
    }
}

#[test]
fn stop_after_a_pause() {
    let now = Utc::now();
    let mut batch = build_batch(now);
    assert_eq!(batch.find_state(&batch.rows[0], now), RowState::Next);
    let late = now + Duration::minutes(STOP_MINUTES + 1);
    assert_eq!(batch.find_state(&batch.rows[0], late), RowState::Failed);
    batch.rows[0].problem = Some("No posts are left.".to_string());
    assert_eq!(batch.find_state(&batch.rows[0], now), RowState::Failed);
    batch.is_open = false;
    assert_eq!(batch.find_state(&batch.rows[1], now), RowState::Failed);
}

#[test]
fn find_open_page() {
    let now = Utc::now();
    let mut batch = build_batch(now);
    assert!(!batch.is_seen(now));
    batch.seen_at = Some(now - Duration::seconds(3));
    assert!(!batch.is_seen(now));
    batch.seen_at = Some(now + Duration::seconds(3));
    assert!(batch.is_seen(now));
}

#[test]
fn list_posts_of_batch() {
    let mut batch = build_batch(Utc::now());
    let ids = [Uuid::from_u128(1), Uuid::from_u128(2)];
    for (row, id) in batch.rows.iter_mut().zip(ids) {
        row.post_id = Some(id);
    }
    assert!(batch.has_post(ids[0]));
    assert!(!batch.has_post(Uuid::from_u128(3)));
}

#[test]
fn build_real_end() {
    let mut batch = build_batch(Utc::now());
    assert_eq!(batch.build_end(2), None);
    batch.weekly = Some(WeeklyEnd {
        monday: NaiveDate::from_ymd_opt(2027, 1, 4).expect("The day is wrong."),
        wanted: 2,
        made: 2,
        reason: None,
    });
    let build = |batch: &PostBatch, made| batch.build_end(made).map(|end| (end.made, end.reason));
    assert_eq!(build(&batch, 2), Some((2, None)));
    assert_eq!(build(&batch, 1), Some((1, None)));
    batch.rows[1].needs_credits = true;
    assert_eq!(build(&batch, 1), Some((1, Some(FewReason::Credits))));
}
