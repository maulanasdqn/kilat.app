use uuid::Uuid;

use super::*;

fn build_product() -> PostProduct {
    PostProduct {
        title: "House Blend".to_string(),
        ..PostProduct::default()
    }
}

#[test]
fn build_idea_for_batch() {
    let angle = ProductAngle::Use;
    let reason = IdeaReason::QuietProduct {
        place: None,
        angle,
        last_days: None,
        is_again: false,
    };
    let mut idea = WeekIdea::build("product:1".to_string(), reason);
    idea.product_id = Some(Uuid::nil());
    let built = idea.build_batch_idea(Some(&build_product()));
    assert_eq!(built.title, "Show how to use House Blend");
    assert_eq!(built.theme.as_deref(), Some("Show how to use House Blend"));
    assert_eq!(built.product_id, Some(Uuid::nil()));
    assert_eq!(built.angle, Some(ProductAngle::Use));
}

#[test]
fn build_ad_batch_idea() {
    let reason = IdeaReason::Ad {
        brand: None,
        days: Some(60),
        line: "Coffee in a box".to_string(),
        is_saved: false,
        is_market: false,
    };
    let idea = WeekIdea::build("ad:1".to_string(), reason);
    let built = idea.build_batch_idea(None);
    assert_eq!(built.title, "Your version of “Coffee in a box”");
    assert_eq!((built.theme, built.idea), (None, None));
}

#[test]
fn build_question_batch_idea() {
    let text = "Is it fresh?".to_string();
    let mut idea = WeekIdea::build("question:1".to_string(), IdeaReason::Question { text });
    idea.question_id = Some(Uuid::nil());
    let built = idea.build_batch_idea(None);
    assert_eq!(built.title, "Answer “Is it fresh?”");
    assert_eq!(built.question_id, Some(Uuid::nil()));
    assert_eq!((built.theme, built.angle), (None, None));
}

#[test]
fn format_back_in_stock() {
    let idea = WeekIdea {
        key: "product:back".into(),
        reason: IdeaReason::BackInStock {
            sold_days: 12,
            back_at: chrono::Utc::now(),
        },
        product_id: None,
        ad_id: None,
        like_id: None,
        question_id: None,
        picture: None,
    };
    let product = PostProduct {
        title: "House Blend".into(),
        ..PostProduct::default()
    };
    let batch = idea.build_batch_idea(Some(&product));
    assert_eq!(batch.title, "Say that House Blend is back");
    assert_eq!(batch.theme.as_deref(), Some("Say that House Blend is back"));
}

#[test]
fn format_theme_of_product() {
    let mut product = PostProduct::default();
    let format = |product: &PostProduct| ProductAngle::Reason.format_theme(product);
    assert_eq!(format(&product), "Say why people buy your product");
    product.title = "House Blend".to_string();
    assert_eq!(format(&product), "Say why people choose House Blend");
    product.link = Some("https://shop.example/blend".to_string());
    assert_eq!(format(&product), "Say why people buy House Blend");
}
