use super::*;
use crate::api::result_types::ResultRow;

const NEXT: &str = include_str!("../../api/samples/next_post.json");
const SAVED: &str = include_str!("../../api/samples/saved_result.json");

#[test]
fn show_first_post() {
    let mut next: NextPost = serde_json::from_str(NEXT).expect("The post did not load.");
    assert_eq!(
        format_next_title(&next),
        "Your first post goes out tomorrow"
    );
    assert_eq!(
        format_next_detail(&next),
        "“When were your beans roasted?” on Instagram and TikTok, at 18:00"
    );
    next.time.day = "December 30".to_string();
    assert_eq!(
        format_next_title(&next),
        "Your first post goes out on December 30"
    );
    assert!(format_first_help(&next).ends_with("likes, comments and shares here"));
    next.is_article = true;
    let line = "One day after it goes out, you add its views and comments here";
    assert_eq!(format_first_help(&next), line);
    next.is_due = true;
    assert_eq!(format_next_title(&next), "Your first post waits for you");
}

#[test]
fn show_way_to_five() {
    let row: ResultRow = serde_json::from_str(SAVED).expect("The answer did not load.");
    let mut way = row.way.expect("There is no next post.");
    assert_eq!(format_way_title(&way), "3 more posts, then kilat compares");
    assert_eq!(
        format_way_line(&way, row.place),
        "With 5 posts on Instagram, you see which ones do better than usual"
    );
    assert_eq!(format_way_next(&way.next), "Next, TikTok, today");
    way.known = 4;
    assert_eq!(format_way_title(&way), "1 more post, then kilat compares");
}
