use super::*;
use crate::api::types::OldPrice;
use crate::api::types::RecentSales;

fn build_product(source: &str, updated_at: &str) -> Product {
    Product {
        id: "p1".into(),
        source: source.into(),
        source_url: "https://harbor.example/products/beans".into(),
        title: "Beans".into(),
        price: Some(185_000),
        currency: "IDR".into(),
        sold_count: Some(10_000),
        rating: None,
        shop_id: None,
        shop_name: None,
        image_url: None,
        image_key: None,
        sales_rank: None,
        launched_at: None,
        age_days: None,
        place_move: None,
        was_price: None,
        color_count: None,
        from_price: None,
        is_sold_out: false,
        updated_at: updated_at.into(),
    }
}

fn build_detail() -> ProductDetail {
    ProductDetail {
        product: build_product("tokopedia", "2026-12-24T08:00:00Z"),
        old_price: None,
        recent_sales: None,
        recent_places: None,
        shop_product_count: None,
        ad_count: 0,
        longest_ad_days: None,
        other_colors: Vec::new(),
    }
}

#[test]
fn format_round_lower_limit() {
    assert_eq!(format_sold(Some(10_000)), "10,000 or more sold");
    assert_eq!(format_sold(Some(7)), "7 sold");
    assert_eq!(format_sold(Some(0)), "0 sold");
    assert_eq!(format_sold(None), HIDDEN_SALES);
}

#[test]
fn format_known_change() {
    let mut detail = build_detail();
    assert_eq!(format_sales(&detail), "10,000 or more sold");
    assert_eq!(format_old_price(&detail), None);
    detail.recent_sales = Some(RecentSales {
        count: 600,
        since: "2026-12-03T08:00:00Z".into(),
    });
    detail.old_price = Some(OldPrice {
        price: 210_000,
        until: "2026-12-03T08:00:00Z".into(),
    });
    assert_eq!(
        format_sales(&detail),
        "10,000 or more sold, about 600 of them since December 3, 2026"
    );
    assert_eq!(
        format_old_price(&detail).as_deref(),
        Some("It was Rp210,000 until December 3, 2026")
    );
}

#[test]
fn format_sources_and_day() {
    let first = build_product("tokopedia", "2026-12-24T08:00:00Z");
    let second = build_product("shopify", "2026-12-24T09:00:00Z");
    let old = build_product("shopify", "2026-12-20T09:00:00Z");
    assert_eq!(format_list_origin(&[]), None);
    assert_eq!(
        format_list_origin(&[first.clone(), second]).as_deref(),
        Some("Numbers from Tokopedia and Shopify, read on December 24, 2026")
    );
    assert_eq!(
        format_list_origin(&[first, old]).as_deref(),
        Some(
            "Numbers from Tokopedia and Shopify, read from December 20, 2026 to December 24, 2026"
        )
    );
}

#[test]
fn format_ad_count_words() {
    assert_eq!(format_ad_lead(1), "1 ad leads to this product");
    assert_eq!(format_ad_lead(3), "3 ads lead to this product");
    assert_eq!(
        format_longest_ad(Some(94), 3),
        "The longest one ran for 94 days"
    );
    assert_eq!(format_longest_ad(Some(1), 1), "It ran for 1 day");
}

#[test]
fn read_product_page() {
    let sample = include_str!("../api/samples/product_page.json");
    let detail: ProductDetail = serde_json::from_str(sample).expect("The answer is not readable.");
    assert_eq!(detail.product.title, "Mug");
    assert_eq!(detail.old_price.map(|old| old.price), Some(6500));
}

#[test]
fn format_product_versions() {
    let mut product = build_product("shopify", "2026-12-24T08:00:00Z");
    product.currency = "USD".into();
    product.price = Some(6_400);
    assert_eq!(format_versions(&product), None);
    assert_eq!(format_row_price(&product), "$64.00");
    product.color_count = Some(3);
    product.from_price = Some(5_800);
    assert_eq!(format_versions(&product).as_deref(), Some("3 versions"));
    assert_eq!(format_row_price(&product), "From $58.00");
    let label = format_version_label((&product, 2), 3);
    assert_eq!(label, "Version 2 of 3, $64.00");
    product.is_sold_out = true;
    let label = format_version_label((&product, 3), 3);
    assert_eq!(label, "Version 3 of 3, $64.00, sold out");
}

#[test]
fn format_offer_words() {
    let mut product = build_product("shopify", "2026-12-23T00:00:00Z");
    product.title = "House blend 340 g".to_string();
    product.price = None;
    assert_eq!(format_offer(&product), "House blend 340 g");
    product.price = Some(2100);
    product.currency = "USD".to_string();
    product.is_sold_out = true;
    assert_eq!(
        format_offer(&product),
        "House blend 340 g, $21.00, sold out"
    );
}
