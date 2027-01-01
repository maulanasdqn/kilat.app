use serde_json::json;

use super::*;
use crate::api::picture_calls::PostPicture;

fn build_own(has_product: bool) -> OwnProducts {
    let product = json!({ "id": "p1", "title": "House Blend", "price": 1400, "currency": "USD",
        "image_url": null, "image_key": null });
    let products = if has_product {
        vec![product]
    } else {
        Vec::new()
    };
    serde_json::from_value(json!({ "is_reading": false, "products": products }))
        .expect("The products are not valid.")
}

fn build_picture(key: &str) -> PostPicture {
    PostPicture {
        image_key: key.to_string(),
        image_url: None,
    }
}

#[test]
fn send_product_on_screen() {
    let own = build_own(true);
    let mut draft = PostRequest::default();
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.product_id.as_deref(), Some("p1"));
    draft.product_id = Some("p2".to_string());
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.product_id.as_deref(), Some("p2"));
    assert_eq!(
        build_shown_request(&PostRequest::default(), None).product_id,
        None
    );
}

#[test]
fn validate_start_of_post() {
    let empty = PostRequest::default();
    assert!(find_start_problem(&empty, Some(&build_own(true))).is_some());
    let mut draft = PostRequest {
        idea: Some("New decaf".to_string()),
        ..PostRequest::default()
    };
    assert!(find_start_problem(&draft, Some(&build_own(true))).is_none());
    assert!(find_start_problem(&draft, None).is_none());
    assert!(find_start_problem(&draft, Some(&build_own(false))).is_some());
    assert_eq!(find_problem_field(&empty), "idea");
    assert_eq!(find_problem_field(&draft), PICTURE_FIELD);
    assert!(find_idea_problem(&draft).is_none());
    assert!(find_idea_problem(&empty).is_some());
    draft.image_key = Some("images/a".to_string());
    assert!(find_start_problem(&draft, Some(&build_own(false))).is_some());
    assert_eq!(find_problem_field(&draft), "product-text");
    draft.product_text = Some("Decaf beans".to_string());
    assert!(find_start_problem(&draft, Some(&build_own(false))).is_none());
}

#[test]
fn use_first_site_picture() {
    let mut own = build_own(false);
    own.subject = serde_json::from_value(json!({
        "text": "Decaf beans", "website": "northbeam.example",
        "choices": [{ "image_key": "images/s", "image_url": "https://cdn.example/s.jpg" }],
    }))
    .expect("The subject is not valid.");
    let draft = PostRequest {
        idea: Some("New decaf".to_string()),
        ..PostRequest::default()
    };
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.image_key.as_deref(), Some("images/s"));
    assert!(find_start_problem(&shown, Some(&own)).is_none());
    own.subject.choices.insert(0, build_picture("images/own"));
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.image_key.as_deref(), Some("images/own"));
    let rows = own.subject.list_pictures(&["images/s".to_string()]);
    let keys: Vec<&str> = rows.iter().map(|row| row.image_key.as_str()).collect();
    assert_eq!(keys, ["images/s", "images/own"]);
}

#[test]
fn accept_start_before_products() {
    let own = OwnProducts {
        is_reading: true,
        ..build_own(false)
    };
    let mut draft = PostRequest {
        idea: Some("New decaf".to_string()),
        ..PostRequest::default()
    };
    assert!(find_start_problem(&draft, Some(&own)).is_none());
    assert!(!has_own_product(&draft));
    draft.image_key = Some("images/a".to_string());
    draft.product_text = Some(" ".to_string());
    assert!(!has_own_product(&draft));
}

#[test]
fn send_brand_without_products() {
    let mut own = build_own(false);
    own.subject.text = "Tally Jar, a budget app".to_string();
    let draft = PostRequest {
        idea: Some("Scan a receipt".to_string()),
        ..PostRequest::default()
    };
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(
        shown.product_text.as_deref(),
        Some("Tally Jar, a budget app")
    );
    assert!(find_start_problem(&shown, Some(&own)).is_some());
    own.subject.choices = vec![build_picture("images/new"), build_picture("images/old")];
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.image_key.as_deref(), Some("images/new"));
    assert!(find_start_problem(&shown, Some(&own)).is_none());
    let reading = OwnProducts {
        is_reading: true,
        ..own
    };
    let shown = build_shown_request(&draft, Some(&reading));
    assert_eq!(shown.product_text, None);
}

#[test]
fn accept_example_without_idea() {
    let draft = PostRequest {
        like_id: Some("a1".to_string()),
        ..PostRequest::default()
    };
    assert!(find_idea_problem(&draft).is_none());
    assert!(find_idea_problem(&PostRequest::default()).is_some());
}

#[test]
fn start_from_own_product() {
    let mut draft = PostRequest {
        angle: Some(ProductAngle::Reason),
        ..PostRequest::default()
    };
    let own = build_own(true);
    let shown = build_shown_request(&draft, Some(&own));
    assert_eq!(shown.angle, Some(ProductAngle::Reason));
    assert!(find_start_problem(&shown, Some(&own)).is_none());
    draft.idea = Some("New decaf".to_string());
    assert_eq!(build_shown_request(&draft, Some(&own)).angle, None);
}
