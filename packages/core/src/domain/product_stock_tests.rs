use super::*;

#[test]
fn format_first_price() {
    let mut product = PostProduct {
        price: Some(2_100),
        currency: "USD".to_string(),
        ..PostProduct::default()
    };
    assert_eq!(product.format_shown_price().as_deref(), Some("$21.00"));
    product.stock.has_more_prices = true;
    assert_eq!(product.format_shown_price().as_deref(), Some("From $21.00"));
    product.price = None;
    assert_eq!(product.format_shown_price(), None);
}

#[test]
fn read_old_product() {
    let old = serde_json::json!({ "title": "House Blend", "currency": "USD", "description": "",
        "photos": [] });
    let product: PostProduct = serde_json::from_value(old).expect("The old product was not read.");
    assert_eq!(product.stock, ProductStock::default());
}
