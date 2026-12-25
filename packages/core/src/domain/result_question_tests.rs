use chrono::TimeZone;
use serde_json::json;

use super::super::post::Post;
use super::super::post_result::{list_results, ResultNumbers, SavedNumbers};
use super::*;

fn find_day(day: u32) -> DateTime<Utc> {
    let found = Utc.with_ymd_and_hms(2026, 12, day, 10, 0, 0).single();
    found.expect("The day is not correct.")
}

fn build_post((id, place, day): (u128, &str, u32)) -> Post {
    let post = json!({
        "id": Uuid::from_u128(id), "product": {}, "language": "en", "state": "ready",
        "started_at": find_day(1), "created_at": find_day(1),
        "posted": [{ "place": place, "posted_at": find_day(day) }],
    });
    serde_json::from_value(post).expect("The post is not correct.")
}

fn build_saved(post: &Post, day: u32) -> SavedNumbers {
    SavedNumbers {
        post_id: post.id,
        turn: post.posted[0].build_turn(),
        numbers: ResultNumbers::default(),
        saved_at: find_day(day),
    }
}

fn build_stop(post: &Post, day: u32) -> QuestionStop {
    QuestionStop {
        post_id: post.id,
        turn: post.posted[0].build_turn(),
        stopped_at: find_day(day),
    }
}

#[test]
fn find_after_one_day() {
    let posts = [(1, "tiktok", 2), (2, "tiktok", 11), (3, "tiktok", 13)].map(build_post);
    let find = |numbers: &[SavedNumbers], day| {
        let rows = list_results(posts.to_vec(), numbers);
        find_asked_result(&rows, &[], find_day(day)).map(|row| row.post.id.as_u128())
    };
    assert_eq!(find(&[], 13), Some(2));
    assert_eq!(find(&[], 14), Some(3));
    assert_eq!(find(&[build_saved(&posts[2], 14)], 14), Some(2));
    assert_eq!(find(&[], 25), None);
}

#[test]
fn stop_after_two_answers() {
    let rows = [2, 3, 4, 5, 12, 13].map(|day| (u128::from(day), "tiktok", day));
    let posts = rows.map(build_post);
    let find = |numbers: &[SavedNumbers], stops: &[QuestionStop], day| {
        let rows = list_results(posts.to_vec(), numbers);
        find_asked_result(&rows, stops, find_day(day)).map(|row| row.post.id.as_u128())
    };
    let first = build_stop(&posts[3], 6);
    assert_eq!(find(&[], std::slice::from_ref(&first), 6), Some(4));
    let both = [first, build_stop(&posts[2], 7)];
    assert_eq!(find(&[], &both, 7), None);
    assert_eq!(find(&[], &both, 13), None);
    assert_eq!(find(&[], &both, 14), Some(13));
    let saved = [build_saved(&posts[0], 8)];
    assert_eq!(find(&saved, &both, 8), Some(3));
    let old = [build_saved(&posts[0], 5)];
    assert_eq!(find(&old, &both, 8), None);
}

#[test]
fn find_next_on_channel() {
    let rows = [
        (1, "instagram", 3),
        (2, "instagram", 5),
        (3, "tiktok", 9),
        (4, "instagram", 7),
        (5, "x", 14),
    ];
    let posts = rows.map(build_post);
    let find = |ids: &[usize]| {
        let numbers: Vec<_> = ids.iter().map(|id| build_saved(&posts[*id], 14)).collect();
        let rows = list_results(posts.to_vec(), &numbers);
        let last = ids.last().map(|id| posts[*id].id);
        let saved = rows.iter().find(|row| Some(row.post.id) == last);
        let saved = saved.expect("The post is not here.");
        let way = find_result_way(&rows, saved, find_day(14))?;
        Some((way.known, way.wanted, way.next.post.id.as_u128()))
    };
    assert_eq!(find(&[0]), Some((1, 5, 4)));
    assert_eq!(find(&[0, 3]), Some((2, 5, 2)));
    assert_eq!(find(&[0, 3, 1]), Some((3, 5, 3)));
    assert_eq!(find(&[0, 3, 1, 2]), None);
}
