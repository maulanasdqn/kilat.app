use kilat_sources::csv_import::{parse_ads, parse_products};

const PRODUCTS: &str = "\u{feff}source,source_url,title,price,currency,sold_count,rating,shop_name,image_url,description
tiktok_shop,https://example.com/p/1,\"Serum, 30ml\",79000,IDR,1200,4.8,Toko A,https://example.com/1.jpg,
tiktok_shop,https://example.com/p/2,Kaos,,IDR,,,,,
";
const AD_HEADER: &str = "source,source_url,title,brand,body,landing_url,video_url,industry,objective,like_count,click_rate";

#[test]
fn parses_products_with_empty_fields() {
    let drafts = parse_products(PRODUCTS).unwrap();
    assert_eq!(drafts[0].title, "Serum, 30ml");
    assert_eq!(drafts[0].sold_count, Some(1200));
    assert_eq!(drafts[1].price, None);
    assert_eq!(drafts[1].image_url, None);
}

#[test]
fn rejects_url_without_http_scheme() {
    let csv = PRODUCTS.replace("https://example.com/p/2", "javascript:alert(1)");
    let message = parse_products(&csv).unwrap_err().to_string();
    assert!(message.contains("Row 2: source_url"), "{message}");
}

#[test]
fn rejects_empty_import() {
    assert!(parse_ads(AD_HEADER).is_err());
}

#[test]
fn rejects_click_rate_above_limit() {
    let row = format!("{AD_HEADER}\ntiktok,https://example.com/a,Promo,,,,,,,5,101");
    assert!(parse_ads(&row).is_err());
    assert!(parse_ads(&row.replace(",101", ",2.5")).is_ok());
}
