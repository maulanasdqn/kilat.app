use chrono::TimeZone;
use serde_json::json;
use uuid::Uuid;

use super::super::post_result::{list_results, ResultNumbers, SavedNumbers};
use super::*;

fn find_day(day: u32) -> DateTime<Utc> {
    let found = Utc.with_ymd_and_hms(2026, 12, day, 10, 0, 0).single();
    found.expect("The day is not correct.")
}

fn build_post(id: u128) -> Post {
    let post = json!({
        "id": Uuid::from_u128(id), "product": {}, "language": "en", "state": "ready",
        "started_at": find_day(1), "created_at": find_day(1), "posted": [
            { "place": "instagram", "posted_at": find_day(3) },
            { "place": "tiktok", "posted_at": find_day(4) },
        ],
    });
    serde_json::from_value(post).expect("The post is not correct.")
}

fn build_saved(post: &Post, (place, views): (usize, i64)) -> SavedNumbers {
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

fn build_results(views: &[i64]) -> Vec<PostResult> {
    let posts: Vec<Post> = (1..).zip(views).map(|(id, _)| build_post(id)).collect();
    let rows = posts.iter().zip(views);
    let mut numbers: Vec<_> = rows
        .map(|(post, views)| build_saved(post, (0, *views)))
        .collect();
    numbers.push(build_saved(&posts[0], (1, 900)));
    list_results(posts, &numbers)
}

fn list_top(results: &[PostResult], day: u32) -> Vec<(u128, PostPlace, i64)> {
    let rows = list_top_posts(results, find_day(day)).into_iter();
    let rows = rows.map(|(post, top)| (post.id.as_u128(), top.place, top.views));
    rows.collect()
}

#[test]
fn list_three_top_posts() {
    let results = build_results(&[800, 100, 700, 300, 200]);
    let wanted = [
        (1, PostPlace::Tiktok, 900),
        (3, PostPlace::Instagram, 700),
        (4, PostPlace::Instagram, 300),
    ];
    assert_eq!(list_top(&results, 20), wanted);
}

#[test]
fn wait_for_five_posts() {
    assert_eq!(list_top(&build_results(&[800, 100, 700, 300]), 20), []);
    let results = build_results(&[800, 100, 700, 300, 200]);
    let late = find_day(20) + Duration::days(90);
    assert!(list_top_posts(&results, late).is_empty());
}

#[test]
fn hide_unseen_posts() {
    let results = build_results(&[1, 0, 0, 0, 0]);
    assert_eq!(list_top(&results, 20), [(1, PostPlace::Tiktok, 900)]);
}
