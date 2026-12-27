use serde_json::json;

use super::*;
use crate::api::result_types::PostOpening;

fn build_ad(days: Option<i64>, is_saved: bool) -> IdeaReason {
    IdeaReason::Ad {
        brand: Some("Harbor Roast".to_string()),
        days,
        line: "Beans six months old".to_string(),
        is_saved,
        is_market: false,
    }
}

fn build_lesson(opening: PostOpening) -> IdeaReason {
    IdeaReason::Lesson {
        opening,
        percent: 200,
        is_carousel: false,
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
    let quiet = |place| IdeaReason::QuietProduct {
        place,
        angle: ProductAngle::Reason,
        last_days: None,
        is_again: false,
    };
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
fn format_ideas_of_brand() {
    let build = |angle| IdeaReason::Subject {
        line: "Tally Jar".to_string(),
        angle,
        is_told: false,
    };
    let list = [
        (ProductAngle::Reason, "Say why people choose Tally Jar"),
        (ProductAngle::Use, "Show how people use Tally Jar"),
        (
            ProductAngle::Question,
            "Answer one question about Tally Jar",
        ),
        (ProductAngle::Detail, "Show one detail of Tally Jar"),
        (ProductAngle::Person, "Say who needs Tally Jar"),
        (ProductAngle::Moment, "Show a good moment for Tally Jar"),
        (ProductAngle::Start, "Say how to start with Tally Jar"),
    ];
    for (angle, title) in list {
        assert_eq!(format_idea_title(&build(angle), None), title);
    }
    let text = "How long do beans stay fresh?".to_string();
    let question = IdeaReason::Question { text };
    let title = "Answer “How long do beans stay fresh?”";
    assert_eq!(format_idea_title(&question, None), title);
    assert_eq!(format_idea_reason(&question), "Buyers ask this on YouTube");
    let market = IdeaReason::Ad {
        brand: Some("Old Pine".to_string()),
        days: Some(61),
        line: "Beans".to_string(),
        is_saved: false,
        is_market: true,
    };
    let reasons = [market, question];
    let line = "brands like yours and questions of buyers";
    assert_eq!(list_sources(reasons.iter()), line);
    let line = "Old Pine runs this ad for 61 days";
    assert_eq!(format_idea_reason(&reasons[0]), line);
}

#[test]
fn format_card_of_ideas() {
    let reasons = [
        IdeaReason::QuietProduct {
            place: None,
            angle: ProductAngle::Reason,
            last_days: None,
            is_again: false,
        },
        build_lesson(PostOpening::Number),
        build_ad(None, false),
        IdeaReason::QuietProduct {
            place: Some(3),
            angle: ProductAngle::Use,
            last_days: None,
            is_again: false,
        },
    ];
    let line = "your shop, your results and your competitors";
    assert_eq!(list_sources(reasons.iter()), line);
    assert_eq!(list_sources(reasons[..1].iter()), "your shop");
    assert_eq!(format_card_title(4), "kilat has 4 ideas for you");
    assert_eq!(
        (format_card_label(4).as_str(), format_card_label(1).as_str()),
        ("See the 4 ideas", "See the idea")
    );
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
    page.wait.is_closed = true;
    let line = "kilat cannot write a new post for you now";
    assert_eq!(format_page_detail((0, 4), &page), line);
}

#[test]
fn format_old_product() {
    let build = |days, is_again| IdeaReason::QuietProduct {
        place: Some(2),
        angle: ProductAngle::Use,
        last_days: Some(days),
        is_again,
    };
    for (days, line) in [
        (0, "Last post today, with a different idea"),
        (1, "Last post yesterday, with a different idea"),
        (13, "Last post 13 days ago, with a different idea"),
        (35, "Last post 5 weeks ago, with a different idea"),
    ] {
        assert_eq!(format_idea_reason(&build(days, false)), line);
    }
    assert_eq!(
        format_idea_reason(&build(63, true)),
        "Last post 9 weeks ago"
    );
}

#[test]
fn format_carousel_idea_words() {
    let reason = IdeaReason::Lesson {
        opening: PostOpening::Plain,
        percent: 300,
        is_carousel: true,
    };
    let title = format_idea_title(&reason, Some("House Blend"));
    assert_eq!(title, "Make a carousel about House Blend");
    let line = "Carousels get 3 times your usual views";
    assert_eq!(format_idea_reason(&reason), line);
}

#[test]
fn format_told_brand() {
    let build = |is_told| IdeaReason::Subject {
        line: "Candle Room".to_string(),
        angle: ProductAngle::Reason,
        is_told,
    };
    let told = "It uses what you told us about your brand";
    assert_eq!(format_idea_reason(&build(true)), told);
    let read = "It uses the words of your website";
    assert_eq!(format_idea_reason(&build(false)), read);
    assert_eq!(list_sources([build(true)].iter()), "your brand");
}
