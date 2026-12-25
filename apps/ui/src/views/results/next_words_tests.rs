use super::*;

const NEXT: &str = include_str!("../../api/samples/next_post.json");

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
    next.is_due = true;
    assert_eq!(format_next_title(&next), "Your first post waits for you");
}
