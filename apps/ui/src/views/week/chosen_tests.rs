use super::*;
use crate::api::picture_calls::PostPicture;

fn build_product(id: &str, title: &str) -> PostProduct {
    PostProduct {
        link: None,
        id: Some(id.to_string()),
        title: title.to_string(),
        price: None,
        currency: "USD".to_string(),
        image_url: None,
        image_key: None,
    }
}

fn build_idea(reason: IdeaReason) -> ChosenIdea {
    ChosenIdea::from(WeekIdea {
        key: "product:1".to_string(),
        reason,
        ad_id: None,
        like_id: None,
        question_id: None,
        product: Some(build_product("1", "Cold Brew")),
        picture: None,
    })
}

#[test]
fn send_shown_picture() {
    let mut idea = WeekIdea {
        key: "subject".to_string(),
        reason: IdeaReason::Subject {
            line: "A budget app".to_string(),
            angle: ProductAngle::Use,
        },
        ad_id: None,
        like_id: None,
        question_id: None,
        product: None,
        picture: None,
    };
    assert_eq!(
        ChosenIdea::from(idea.clone()).build_request().image_key,
        None
    );
    idea.picture = Some(PostPicture {
        image_key: "images/s".to_string(),
        image_url: Some("https://cdn.example/s.jpg".to_string()),
    });
    let request = ChosenIdea::from(idea).build_request();
    assert_eq!(request.image_key.as_deref(), Some("images/s"));
    assert_eq!(request.angle, Some(ProductAngle::Use));
}

#[test]
fn send_new_product() {
    let launched_at = "2026-12-22T00:00:00Z".to_string();
    let mut idea = build_idea(IdeaReason::NewProduct { launched_at });
    let request = idea.build_request();
    assert_eq!(request.title, "Show the new Cold Brew");
    assert_eq!(
        (request.idea, request.theme.as_deref()),
        (None, Some("Show the new Cold Brew"))
    );
    assert_eq!(request.product_id.as_deref(), Some("1"));
    idea.set_product(build_product("2", "Coffee mug"));
    let request = idea.build_request();
    assert_eq!(request.title, "Say why people buy Coffee mug");
    assert_eq!(
        (request.idea, request.theme.as_deref()),
        (None, Some("Say why people buy Coffee mug"))
    );
}

#[test]
fn send_ad_without_text() {
    let reason = IdeaReason::Ad {
        brand: None,
        days: Some(40),
        line: "Beans six months old".to_string(),
        is_saved: false,
        is_market: false,
    };
    let mut idea = build_idea(reason);
    idea.ad_id = Some("ad".to_string());
    idea.set_words(" Your version of “Beans six months old” ");
    assert_eq!(idea.build_request().idea, None);
    idea.set_words("Old beans are sad");
    let request = idea.build_request();
    assert_eq!(request.title, "Old beans are sad");
    assert_eq!(request.idea.as_deref(), Some("Old beans are sad"));
    assert_eq!(request.ad_id.as_deref(), Some("ad"));
}

#[test]
fn send_own_idea() {
    let mut idea = ChosenIdea::build_own(1);
    assert!(idea.is_own());
    idea.set_words("We open at 7 now");
    let request = idea.build_request();
    assert_eq!(
        (request.title.as_str(), request.product_id),
        ("We open at 7 now", None)
    );
    assert_eq!(request.idea.as_deref(), Some("We open at 7 now"));
    assert_eq!(request.theme, None);
}

#[test]
fn count_rows_with_credits() {
    assert_eq!((count_shown(4, 2), count_shown(4, 80)), (2, 4));
    assert!(!has_free_row(4, 2));
    assert!(has_free_row(4, 80));
    assert!(!has_free_row(5, 80));
}

#[test]
fn use_angle_after_change() {
    let mut idea = build_idea(IdeaReason::QuietProduct {
        place: Some(3),
        angle: ProductAngle::Use,
        last_days: None,
        is_again: false,
    });
    idea.set_product(build_product("2", "Coffee mug"));
    assert_eq!(idea.format_title(), "Show how to use Coffee mug");
}

#[test]
fn send_question_of_buyer() {
    let mut idea = build_idea(IdeaReason::Question {
        text: "Is it fresh?".to_string(),
    });
    idea.question_id = Some("7".to_string());
    let request = idea.build_request();
    assert_eq!(request.title, "Answer “Is it fresh?”");
    assert_eq!(request.question_id.as_deref(), Some("7"));
    assert_eq!((request.theme, request.idea), (None, None));
    assert_eq!(request.angle, None);
    idea.set_words("Fresh for a month");
    let request = idea.build_request();
    assert_eq!(request.question_id.as_deref(), Some("7"));
    assert_eq!(request.idea.as_deref(), Some("Fresh for a month"));
    assert_eq!(ChosenIdea::build_own(1).build_request().angle, None);
}
