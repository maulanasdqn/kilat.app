use kilat_sources::collect::count_text::parse_minor_units;
use kilat_sources::collect::{
    build_job_request, parse_rows, CollectRequest, CollectSource, CollectedRows,
};
use serde_json::{json, Value};

fn build_request(query: &str) -> CollectRequest {
    CollectRequest {
        source: CollectSource::Shopify,
        query: query.to_string(),
        country: Some("us".to_string()),
        is_name: false,
        is_full: false,
    }
}

fn build_extracted(shop: &Value) -> Value {
    json!({ "script": {
        "shop": shop,
        "products": [
            { "title": "Wool Runner", "url": "https://www.example-shop.com/products/wool-runner",
              "price": "98.50", "image": "https://cdn.shopify.com/a.jpg",
              "launched_at": "2025-08-06T14:20:28-07:00", "rank": 2,
              "description": "Warm wool shoes" },
            { "title": "No link", "url": null, "price": "1.00" }
        ]
    }})
}

#[test]
fn build_shopify_domain_request() {
    let request = build_job_request(&build_request(
        " HTTPS://Www.Example-Shop.com/collections/all ",
    ))
    .expect("The Shopify request failed.");
    assert_eq!(request.url, "https://www.example-shop.com/");
    let script = request.script.expect("The request has no script.");
    assert!(script.contains("MAX_PAGES = 1;"));
    let full = CollectRequest {
        is_full: true,
        ..build_request("glow.com")
    };
    let full = build_job_request(&full).expect("The full request failed.");
    let script = full.script.expect("The request has no script.");
    assert!(script.contains("MAX_PAGES = 4;"));
}

#[test]
fn reject_internal_shop_domains() {
    for query in [
        "localhost",
        "10.0.0.1",
        "kilat-api.kilat.svc",
        "shop",
        "a b.com",
    ] {
        let result = build_job_request(&build_request(query));
        assert!(result.is_err(), "{query} was accepted.");
    }
}

#[test]
fn read_shop_and_products() {
    let shop = json!({ "domain": "www.example-shop.com", "name": "Example", "currency": "USD",
        "country": "US", "product_count": 328, "ship_country_count": 30 });
    let rows = parse_rows(&build_request("any"), &build_extracted(&shop))
        .expect("The Shopify rows did not parse.");
    let CollectedRows::Shop(shop, products) = rows else {
        panic!("The Shopify source did not give a shop.");
    };
    assert_eq!(shop.name, "Example");
    assert_eq!(shop.product_count, Some(328));
    assert_eq!(products.len(), 1);
    assert_eq!(products[0].price, Some(9850));
    assert_eq!(products[0].currency, "USD");
    assert_eq!(products[0].sales_rank, Some(2));
    assert!(products[0].launched_at.is_some());
    let text = products[0].description.as_deref();
    assert_eq!(text, Some("Warm wool shoes"));
}

#[test]
fn reject_site_without_meta() {
    let request = build_request("any");
    let result = parse_rows(&request, &build_extracted(&Value::Null));
    assert!(result.is_err());
    let other = json!({ "script": { "shop": null, "products": [], "is_other_site": true } });
    let rows = parse_rows(&request, &other);
    assert!(matches!(rows, Ok(CollectedRows::OtherSite)));
}

#[test]
fn parse_minor_units_decimals() {
    assert_eq!(parse_minor_units("14.00", 2), Some(1400));
    assert_eq!(parse_minor_units("14.5", 2), Some(1450));
    assert_eq!(parse_minor_units("150000.00", 0), Some(150_000));
    assert_eq!(parse_minor_units("abc", 2), None);
}

#[test]
fn read_shop_site_stack() {
    let shop = json!({ "domain": "www.example-shop.com", "name": "Example", "currency": "USD" });
    let mut extracted = build_extracted(&shop);
    extracted["script"]["stack"] = json!({
        "script_urls": [
            "static.klaviyo.com/onsite/js/abc/klaviyo.js",
            "cdn.shopify.com/extensions/01a2/pushowl-373-f64/assets/a.js"
        ],
        "marks": [],
        "pixel_keys": ["4383523:pixelCode", "2329312:pixel_id|pixel_type", ":"],
        "social_urls": ["https://instagram.com/example/"],
        "theme": "Dawn"
    });
    let rows =
        parse_rows(&build_request("any"), &extracted).expect("The Shopify rows did not parse.");
    let CollectedRows::Shop(shop, _) = rows else {
        panic!("The Shopify source did not give a shop.");
    };
    let stack = shop
        .stack
        .expect("The shop script gave a stack, but the shop has none.");
    assert_eq!(stack.theme.as_deref(), Some("Dawn"));
    assert_eq!(stack.apps, vec!["Klaviyo", "PushOwl"]);
    assert_eq!(stack.pixels, vec!["Meta", "TikTok"]);
    assert_eq!(stack.socials.len(), 1);
}

#[test]
fn read_shop_without_stack() {
    let shop = json!({ "domain": "www.example-shop.com", "name": "Example", "currency": "USD" });
    let rows = parse_rows(&build_request("any"), &build_extracted(&shop))
        .expect("The Shopify rows did not parse.");
    let CollectedRows::Shop(shop, _) = rows else {
        panic!("The Shopify source did not give a shop.");
    };
    assert!(shop.stack.is_none());
}
