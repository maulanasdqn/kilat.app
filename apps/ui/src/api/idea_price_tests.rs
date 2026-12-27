use serde_json::json;

use super::*;

fn build_page(left: i64) -> IdeaPage {
    let page = json!({ "ideas": [], "has_products": true, "is_reading": false,
        "posts_left": left / 74, "needs_email": false, "post_credits": 74,
        "card_credits": 74, "credits_left": left });
    serde_json::from_value(page).unwrap()
}

#[test]
fn count_real_prices() {
    let rows = [false, true, false, false];
    let page = build_page(370);
    assert_eq!(page.count_credits(&rows), Some(370));
    assert_eq!(page.count_shown(&rows), 4);
    assert!(!page.has_free_row(&rows));
    assert!(build_page(444).has_free_row(&rows));
    let page = build_page(4 * 74);
    assert_eq!(page.count_shown(&rows), 3);
    assert_eq!(build_page(147).count_shown(&rows), 1);
    assert_eq!(build_page(1_000).count_shown(&[false; 7]), 5);
}

#[test]
fn count_without_credits() {
    let page = IdeaPage {
        post_credits: None,
        card_credits: None,
        credits_left: None,
        ..build_page(148)
    };
    assert_eq!(page.count_credits(&[true]), None);
    assert_eq!(page.count_shown(&[true, false, false]), 2);
    assert!(page.has_free_row(&[true]));
    assert!(!page.has_free_row(&[true, false]));
}
