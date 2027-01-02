use kilat_core::domain::post_price::ProductRead;
use kilat_core::domain::product_stock::ProductStock;
use kilat_sources::collect::{build_product_request, read_product_page};
use serde_json::json;

#[test]
fn build_request_for_product() {
    let request = build_product_request("https://glow.com/products/house-blend?variant=4#top")
        .expect("The link has no request.");
    assert_eq!(request.url, "https://glow.com/products/house-blend");
    let script = request.script.unwrap_or_default();
    assert!(script.contains("is_sold_out") && !script.contains("READ_SIZES"));
    for link in [
        "https://glow.com/pages/about",
        "https://glow.com/products/",
        "http://127.0.0.1/products/house",
        "https://db.internal/products/house",
    ] {
        assert!(build_product_request(link).is_err(), "{link}");
    }
}

#[test]
fn read_price_and_choices() {
    let page = json!({ "script": { "price": "14.50", "choices": "Size: 250 g, 1 kg",
        "description": "Fresh", "details": "Fresh. Bag of paper",
        "lowest_price": "4.00", "is_sold_out": false, "has_more_prices": true,
        "photos": ["https://cdn.glow.com/1.jpg", "http://127.0.0.1/2.jpg", 3] } });
    let found = ProductRead::Found {
        price: 1_450,
        choices: "Size: 250 g, 1 kg".to_string(),
        description: "Fresh. Bag of paper".to_string(),
        photos: vec!["https://cdn.glow.com/1.jpg".to_string()],
        stock: ProductStock {
            is_sold_out: false,
            has_more_prices: true,
            lowest_price: Some(400),
        },
    };
    assert_eq!(read_product_page(&page, "USD"), found);
    let gone = json!({ "script": { "is_gone": true } });
    assert_eq!(read_product_page(&gone, "USD"), ProductRead::Gone);
    for page in [
        json!({}),
        json!({ "script": null }),
        json!({ "script": { "price": "ask" } }),
    ] {
        assert_eq!(read_product_page(&page, "USD"), ProductRead::Unread);
    }
}
