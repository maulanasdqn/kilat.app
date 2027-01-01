use chrono::TimeZone;
use serde_json::json;

use super::super::post::Post;
use super::super::post_result::{list_results, SavedNumbers};
use super::super::week_idea::IdeaReason;
use super::*;

fn find_day(day: u32) -> DateTime<Utc> {
    let found = Utc.with_ymd_and_hms(2026, 12, day, 10, 0, 0).single();
    found.expect("The day is not correct.")
}

fn build_post(id: u32) -> Post {
    let post = json!({
        "id": Uuid::from_u128(id.into()), "product": {}, "language": "en", "state": "ready",
        "words": { "first_line": format!("Line {id}"), "text": "", "last_line": "" },
        "started_at": find_day(1), "created_at": find_day(1),
        "posted": [{ "place": "instagram", "posted_at": find_day(id) }],
    });
    serde_json::from_value(post).expect("The post is not correct.")
}

fn build_results(views: &[i64]) -> Vec<PostResult> {
    let rows = (1..).zip(views);
    let rows = rows.map(|(id, views)| {
        let post = build_post(id);
        let saved = SavedNumbers {
            post_id: post.id,
            turn: post.posted[0].build_turn(),
            numbers: ResultNumbers {
                views: *views,
                ..ResultNumbers::default()
            },
            saved_at: find_day(id + 1),
        };
        (post, saved)
    });
    let (posts, numbers): (Vec<_>, Vec<_>) = rows.unzip();
    list_results(posts, &numbers)
}

#[test]
fn find_best_new_result() {
    let results = build_results(&[900, 100, 100, 100, 100, 210, 120]);
    let now = find_day(14);
    let best = find_week_result(&results, (now, &[])).expect("There is no result.");
    assert_eq!(best.name, "“Line 6”");
    assert_eq!((best.numbers.views, best.percent), (210, Some(210)));
    let sent = [best.key];
    let next = find_week_result(&results, (now, &sent)).expect("There is no result.");
    assert_eq!(next.name, "“Line 7”");
}

#[test]
fn hide_old_results() {
    let results = build_results(&[300, 0]);
    assert!(find_week_result(&results, (find_day(20), &[])).is_none());
    let found = find_week_result(&results, (find_day(9), &[]));
    assert_eq!(found.and_then(|result| result.percent), None);
    assert!(find_week_result(&results[..1], (find_day(9), &[])).is_none());
}

#[test]
fn build_page_of_idea() {
    let mut idea = WeekIdea {
        key: "question:1".to_string(),
        reason: IdeaReason::Question {
            text: "Do beans go stale?".to_string(),
        },
        product_id: None,
        ad_id: None,
        like_id: None,
        question_id: Some(Uuid::nil()),
        picture: None,
    };
    let page = format!("/create/question/{}", Uuid::nil());
    assert_eq!(idea.build_page_path(), page);
    idea.question_id = None;
    assert_eq!(idea.build_page_path(), "/publish/week");
}
