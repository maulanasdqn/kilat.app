use serde_json::json;

use super::*;

fn build_ad(days: Option<i64>, is_saved: bool) -> IdeaReason {
    IdeaReason::Ad {
        brand: Some("Harbor Roast".to_string()),
        days,
        line: "Beans six months old".to_string(),
        is_saved,
    }
}

fn build_lesson(opening: PostOpening) -> IdeaReason {
    IdeaReason::Lesson {
        opening,
        percent: 200,
    }
}

#[test]
fn format_ideas_of_results() {
    let question = build_lesson(PostOpening::Question);
    let title = format_idea_title(&question, Some("House Blend"));
    assert_eq!(title, "Ask a question about House Blend");
    assert_eq!(
        format_idea_reason(&question),
        "Questions get twice your usual views"
    );
    let best = IdeaReason::BestPost {
        percent: 300,
        posted_at: "2020-10-04T12:00:00Z".to_string(),
        line: "Fresh beans".to_string(),
    };
    assert_eq!(
        format_idea_title(&best, None),
        "Another post like “Fresh beans”"
    );
    let line = format_idea_reason(&best);
    assert!(
        line.starts_with("This post got 3 times your usual views"),
        "{line}"
    );
}

#[test]
fn format_ideas_of_shop() {
    let quiet = |place| IdeaReason::QuietProduct { place };
    let title = format_idea_title(&quiet(Some(2)), Some("Decaf"));
    assert_eq!(title, "Say why people buy Decaf");
    let line = "Number 2 in your shop, with no post yet";
    assert_eq!(format_idea_reason(&quiet(Some(2))), line);
    assert_eq!(format_idea_reason(&quiet(None)), "It has no post yet");
}

#[test]
fn format_ideas_of_ads() {
    let line = "Harbor Roast runs this ad for 214 days";
    assert_eq!(format_idea_reason(&build_ad(Some(214), false)), line);
    assert_eq!(
        format_idea_reason(&build_ad(None, true)),
        "You saved this ad"
    );
    let title = format_idea_title(&build_ad(None, true), None);
    assert_eq!(title, "Your version of “Beans six months old”");
}

#[test]
fn format_card_of_ideas() {
    let reasons = [
        IdeaReason::QuietProduct { place: None },
        build_lesson(PostOpening::Number),
        build_ad(None, false),
        IdeaReason::QuietProduct { place: Some(3) },
    ];
    let line = "They come from your shop, your results and your competitors";
    assert_eq!(format_sources(reasons.iter()), line);
    assert_eq!(
        format_sources(reasons[..1].iter()),
        "They come from your shop"
    );
    assert_eq!(format_card_title(4), "kilat has 4 ideas for you");
    assert_eq!(
        (format_card_label(4).as_str(), format_card_label(1).as_str()),
        ("See the 4 ideas", "See the idea")
    );
}

#[test]
fn format_price_of_week() {
    assert_eq!(
        format_write_label(4, Some(74)),
        "Write 4 posts, 296 credits"
    );
    assert_eq!(format_write_label(1, None), "Write 1 post");
    assert_eq!(
        format_idea_limit((4, 2), false).as_deref(),
        Some("You have credits for 2 posts")
    );
    let line = "You can write 2 posts now. Confirm your email to write more";
    assert_eq!(format_idea_limit((4, 2), true).as_deref(), Some(line));
    assert_eq!(format_idea_limit((4, 4), true), None);
}

#[test]
fn format_ideas_detail() {
    let mut page: IdeaPage = serde_json::from_value(json!({ "ideas": [], "has_products": true,
        "is_reading": false, "posts_left": 4, "needs_email": false, "post_credits": 74 }))
    .expect("The page is not valid.");
    assert_eq!(format_page_detail((4, 4), &page), "Tap one to change it");
    assert_eq!(format_page_detail((0, 4), &page), "You removed all ideas");
    let line = "kilat has no ideas for you now";
    assert_eq!(format_page_detail((0, 0), &page), line);
    page.posts_left = 0;
    let line = "kilat cannot write a new post for you now";
    assert_eq!(format_page_detail((0, 4), &page), line);
    assert_eq!(format_idea_limit((4, 0), false), None);
}
