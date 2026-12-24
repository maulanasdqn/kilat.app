use serde_json::json;

use super::*;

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
    draft.image_key = Some("images/a".to_string());
    assert!(find_start_problem(&draft, Some(&build_own(false))).is_some());
    draft.product_text = Some("Decaf beans".to_string());
    assert!(find_start_problem(&draft, Some(&build_own(false))).is_none());
}
