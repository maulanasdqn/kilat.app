use serde_json::json;

use super::*;

fn build_page(credits: Option<i64>) -> IdeaPage {
    let page = json!({ "ideas": [], "has_products": true, "is_reading": false,
        "posts_left": 9, "needs_email": false, "post_credits": credits,
        "card_credits": credits, "credits_left": credits.map(|_| 700) });
    serde_json::from_value(page).unwrap()
}

#[test]
fn format_price_of_week() {
    let page = build_page(Some(74));
    let label = format_write_label(&[true, false, false, false], &page);
    assert_eq!(label, "Write 3 posts and 1 carousel, 370 credits");
    let label = format_write_label(&[false; 4], &page);
    assert_eq!(label, "Write 4 posts, 296 credits");
    let label = format_write_label(&[true], &page);
    assert_eq!(label, "Write 1 carousel, 148 credits");
    assert_eq!(format_idea_price(&page).as_deref(), Some("148 credits"));
    let page = build_page(None);
    assert_eq!(format_write_label(&[false], &page), "Write 1 post");
    assert_eq!(format_idea_price(&page), None);
}
