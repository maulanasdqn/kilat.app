use super::*;
use crate::domain::post_plan::{PostPlace, PostPlan};

fn build_post(first_line: &str, days: i64) -> Post {
    Post {
        words: PostWords {
            first_line: first_line.to_string(),
            ..PostWords::default()
        },
        created_at: Utc::now() - Duration::days(days),
        ..Post::build_test()
    }
}

#[test]
fn find_changed_post() {
    let mut post = build_post("Fresh", 0);
    let words = post.words.clone();
    assert!(post.is_same_post(&words, None));
    post.product.image_key = Some("new.jpg".to_string());
    assert!(!post.is_same_post(&words, None));
    assert!(post.is_same_post(&words, Some("new.jpg")));
    post.words.text = "New".to_string();
    assert!(!post.is_same_post(&words, Some("new.jpg")));
}

#[test]
fn list_posts_without_plan() {
    let mut used = build_post("Used", 1);
    used.used_at = Some(Utc::now());
    let mut planned = build_post("Planned", 1);
    planned.plan = Some(PostPlan {
        places: vec![PostPlace::Instagram],
        goes_out_at: Utc::now() + Duration::hours(2),
        time_zone: "UTC".to_string(),
        remind_to: None,
        is_half_day: false,
    });
    let mut changing = build_post("Changing", 2);
    changing.state = PostState::Writing;
    let mut new = build_post("", 1);
    new.state = PostState::Writing;
    let ready = build_post("Ready", 3);
    let old = build_post("Old", REVIEW_DAYS);
    let open = list_open_posts(vec![used, planned, changing, new, ready, old], Utc::now());
    let lines = open.into_iter().map(|post| post.words.first_line);
    assert_eq!(lines.collect::<Vec<_>>(), ["Ready", "Changing"]);
}
