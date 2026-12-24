use kilat_sources::collect::{
    build_job_request, parse_rows, CollectRequest, CollectSource, CollectedRows,
};
use serde_json::{json, Value};

fn build_request(source: CollectSource, query: &str) -> CollectRequest {
    CollectRequest {
        source,
        query: query.to_string(),
        country: Some("us".to_string()),
    }
}

fn expect_products(
    source: CollectSource,
    extracted: &Value,
) -> Vec<kilat_core::domain::marketing::ProductDraft> {
    match parse_rows(&build_request(source, "any"), extracted)
        .expect("Rows did not parse. Check the collector for the source.")
    {
        CollectedRows::Products(products) => products,
        _ => panic!("The source gave other rows. Expected products."),
    }
}

fn expect_ads(
    source: CollectSource,
    extracted: &Value,
) -> Vec<kilat_core::domain::marketing::AdDraft> {
    match parse_rows(&build_request(source, "any"), extracted)
        .expect("Rows did not parse. Check the collector for the source.")
    {
        CollectedRows::Ads(ads) => ads,
        _ => panic!("The source gave other rows. Expected ads."),
    }
}

#[test]
fn builds_meta_request_with_script() {
    let request = build_job_request(&build_request(CollectSource::MetaAds, " skincare "))
        .expect("Meta request failed.");
    assert!(request.url.contains("country=US"), "{}", request.url);
    assert!(request.url.contains("q=skincare"), "{}", request.url);
    assert!(request.script.is_some());
    assert!(request.wait_for_api.is_none());
}

#[test]
fn builds_tokopedia_request_with_api_capture() {
    let request = build_job_request(&build_request(CollectSource::Tokopedia, "kopi susu"))
        .expect("Tokopedia request failed.");
    assert_eq!(request.url, "https://www.tokopedia.com/search?q=kopi+susu");
    assert_eq!(
        request.wait_for_api.as_deref(),
        Some("SearchProductV5Query")
    );
}

#[test]
fn rejects_google_query_without_domain() {
    let result = build_job_request(&build_request(CollectSource::GoogleAds, "skincare"));
    assert!(result.is_err());
}

#[test]
fn rejects_empty_query() {
    assert!(build_job_request(&build_request(CollectSource::Lazada, "  ")).is_err());
}

#[test]
fn reads_meta_ads_from_script() {
    let items = json!([
        {"id": "1", "brand": "SKIN1004", "title": "{{product.name}}", "body": "Pure skincare\nSecond line", "landing_url": "https://shop.example/a", "video_url": null, "categories": ["Shopping"], "image_url": "https://scontent.example/i.jpg", "start_date": 1_766_000_000_i64, "platforms": ["FACEBOOK", "INSTAGRAM"], "cta": "Shop now"},
        {"id": "2", "brand": "Noy", "title": "{{product.brand}}", "body": "{{product.brand}}"},
        {"id": null, "brand": "Broken"}
    ]);
    let extracted = json!({"script": items.to_string()});
    let ads = expect_ads(CollectSource::MetaAds, &extracted);
    assert_eq!(ads.len(), 2);
    assert_eq!(ads[1].title, "Noy");
    assert_eq!(ads[1].body, None);
    assert_eq!(ads[0].title, "Pure skincare");
    assert_eq!(
        ads[0].source_url,
        "https://www.facebook.com/ads/library/?id=1"
    );
    assert_eq!(ads[0].industry.as_deref(), Some("Shopping"));
    assert_eq!(
        ads[0].image_url.as_deref(),
        Some("https://scontent.example/i.jpg")
    );
    assert_eq!(
        ads[0].started_at.map(|time| time.timestamp()),
        Some(1_766_000_000)
    );
    assert_eq!(ads[0].platforms, ["facebook", "instagram"]);
    assert_eq!(ads[0].call_to_action.as_deref(), Some("Shop now"));
}

#[test]
fn reads_google_creatives_from_api() {
    let response = json!({"1": [{"1": "AR1", "2": "CR1", "6": {"1": "1669820629"}, "7": {"1": "1798086548"}, "12": "Brand Ltd", "14": "brand.com", "3": {"3": {"2": "<img src=\"https://tpc.example/i.png\" height=\"1\">"}}}]});
    let extracted = json!({"api:https://adstransparency.google.com/anji/_/rpc/SearchService/SearchCreatives?authuser=": response.to_string()});
    let ads = expect_ads(CollectSource::GoogleAds, &extracted);
    assert_eq!(ads[0].brand.as_deref(), Some("Brand Ltd"));
    assert_eq!(ads[0].title, "Brand Ltd on Google");
    let days = [ads[0].started_at, ads[0].last_shown_at];
    assert_eq!(
        days.map(|day| day.map(|time| time.timestamp())),
        [Some(1_669_820_629), Some(1_798_086_548)]
    );
    assert_eq!(
        ads[0].image_url.as_deref(),
        Some("https://tpc.example/i.png")
    );
    assert_eq!(ads[0].body, None);
    assert_eq!(ads[0].landing_url.as_deref(), Some("https://brand.com"));
}

#[test]
fn reads_empty_google_answer() {
    let extracted = json!({"api:https://adstransparency.google.com/anji/_/rpc/SearchService/SearchCreatives": {}});
    assert!(expect_ads(CollectSource::GoogleAds, &extracted).is_empty());
}

#[test]
fn reads_tokopedia_products_from_api() {
    let product = json!({"name": "Ella Skincare", "url": "https://www.tokopedia.com/shop/ella?extParam=x", "price": {"number": 99_000}, "rating": "5.0", "shop": {"name": "Ella Store"}, "mediaURL": {"image": "https://img.example/1.jpg"}, "labelGroups": [{"position": "ri_product_credibility", "title": "1rb+ terjual"}]});
    let extracted = json!({"api:https://gql.tokopedia.com/graphql/SearchProductV5Query": [{"data": {"searchProductV5": {"data": {"products": [product]}}}}]});
    let products = expect_products(CollectSource::Tokopedia, &extracted);
    assert_eq!(
        products[0].source_url,
        "https://www.tokopedia.com/shop/ella"
    );
    assert_eq!(products[0].price, Some(99_000));
    assert_eq!(products[0].sold_count, Some(1_000));
    assert_eq!(products[0].rating, Some(5.0));
}

#[test]
fn reads_lazada_products_from_script() {
    let items = json!([{"title": "Glad2Glow Serum", "url": "https://www.lazada.co.id/products/pdp-i1.html", "price": "Rp82.000", "sold": "42.4K sold", "image": "https://img.lazcdn.com/1.jpg"}]);
    let extracted = json!({"script": items});
    let products = expect_products(CollectSource::Lazada, &extracted);
    assert_eq!(products[0].price, Some(82_000));
    assert_eq!(products[0].sold_count, Some(42_400));
}

#[test]
fn fails_when_script_result_is_missing() {
    assert!(parse_rows(&build_request(CollectSource::Lazada, "any"), &json!({})).is_err());
}

#[test]
fn asks_each_ad_source_for_the_country() {
    let sources = [
        (CollectSource::MetaAds, "coffee", "country=DE"),
        (CollectSource::GoogleAds, "harbor.example", "region=DE"),
    ];
    for (source, query, part) in sources {
        let mut request = build_request(source, query);
        request.country = Some("de".to_string());
        let job = build_job_request(&request).expect("The request did not build.");
        assert!(job.url.contains(part), "{}", job.url);
        request.country = None;
        assert!(build_job_request(&request).is_err());
    }
}

#[test]
fn keeps_the_country_with_each_ad() {
    let items = json!([{"id": "1", "brand": "Harbor", "body": "Fresh beans"}]);
    let ads = expect_ads(CollectSource::MetaAds, &json!({ "script": items }));
    assert_eq!(ads[0].countries, ["US"]);
}
