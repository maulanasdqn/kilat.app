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
    let reason = IdeaReason::QuietProduct { place: None, angle };
    let mut idea = WeekIdea::build("product:1".to_string(), reason);
    idea.product_id = Some(Uuid::nil());
    let built = idea.build_batch_idea(Some(&build_product()));
    assert_eq!(built.title, "Show how to use House Blend");
    assert_eq!(built.theme.as_deref(), Some("Show how to use House Blend"));
    assert_eq!(built.product_id, Some(Uuid::nil()));
}

#[test]
fn build_ad_batch_idea() {
    let reason = IdeaReason::Ad {
        brand: None,
        days: Some(60),
        line: "Coffee in a box".to_string(),
        is_saved: false,
    };
    let idea = WeekIdea::build("ad:1".to_string(), reason);
    let built = idea.build_batch_idea(None);
    assert_eq!(built.title, "Your version of “Coffee in a box”");
    assert_eq!((built.theme, built.idea), (None, None));
}
