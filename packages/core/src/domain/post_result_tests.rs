use chrono::TimeZone;
use serde_json::json;

use super::*;

fn find_day(day: u32) -> DateTime<Utc> {
    let found = Utc.with_ymd_and_hms(2026, 12, day, 10, 0, 0).single();
    found.expect("The day is not correct.")
}

fn build_post(id: u128, posted: &serde_json::Value) -> Post {
    let post = json!({
        "id": Uuid::from_u128(id), "product": {}, "language": "en", "state": "ready",
        "started_at": find_day(1), "created_at": find_day(1), "posted": posted,
    });
    serde_json::from_value(post).expect("The post is not correct.")
}

fn build_saved(post: &Post, place: usize, views: i64) -> SavedNumbers {
    let numbers = ResultNumbers {
        views,
        ..ResultNumbers::default()
    };
    SavedNumbers {
        post_id: post.id,
        turn: post.posted[place].build_turn(),
        numbers,
        saved_at: find_day(9),
    }
}

#[test]
fn list_each_channel() {
    let posted = json!([
        { "place": "instagram", "posted_at": find_day(3) },
        { "place": "tiktok", "posted_at": find_day(5) },
        { "place": "instagram", "posted_at": find_day(7) },
    ]);
    let post = build_post(1, &posted);
    let numbers = [build_saved(&post, 0, 4_820)];
    let rows = list_results(vec![post], &numbers);
    let views = |row: &PostResult| row.find_count(ResultKind::Views);
    let days: Vec<_> = rows.iter().map(|row| row.posted.posted_at).collect();
    assert_eq!(days, [find_day(7), find_day(5), find_day(3)]);
    let views: Vec<_> = rows.iter().map(views).collect();
    assert_eq!(views, [None, None, Some(4_820)]);
    assert_eq!(rows[2].find_count(ResultKind::Likes), None);
}

#[test]
fn find_after_one_day() {
    let build_old = |id, day| {
        let posted = json!([{ "place": "tiktok", "posted_at": find_day(day) }]);
        build_post(id, &posted)
    };
    let posts = vec![build_old(1, 2), build_old(2, 11), build_old(3, 13)];
    let find = |numbers: &[SavedNumbers], day| {
        let rows = list_results(posts.clone(), numbers);
        find_asked_result(&rows, find_day(day)).map(|row| row.post.id.as_u128())
    };
    assert_eq!(find(&[], 13), Some(2));
    assert_eq!(find(&[], 14), Some(3));
    assert_eq!(find(&[build_saved(&posts[2], 0, 5)], 14), Some(2));
    assert_eq!(find(&[], 25), None);
}

#[test]
fn reject_wrong_numbers() {
    let build = |views, likes| ResultNumbers {
        views,
        likes,
        ..ResultNumbers::default()
    };
    assert!(build(0, None).validate().is_ok());
    assert!(build(2_300, Some(118)).validate().is_ok());
    assert!(build(-1, None).validate().is_err());
    assert!(build(5, Some(-2)).validate().is_err());
    assert!(build(i64::MAX, None).validate().is_err());
}
