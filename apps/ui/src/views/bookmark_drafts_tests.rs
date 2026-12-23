use super::*;
use crate::api::shop_types::ProductCard;

fn build_shop() -> ShopSummary {
    let product = ProductCard {
        id: "p1".into(),
        title: "Balm".into(),
        price: None,
        currency: "USD".into(),
        image_url: Some("https://cdn.example.com/p.png".into()),
        image_key: None,
        source_url: String::new(),
        sales_rank: None,
        launched_at: None,
    };
    serde_json::from_value::<ShopSummary>(serde_json::json!({
        "id": "s1", "domain": "glossier.com", "name": "Glossier", "currency": "USD",
        "country": null, "description": null, "product_count": null, "ship_country_count": null,
        "updated_at": "", "launch_count": 0, "ranked_count": 0, "product_change": 0,
        "top_products": [],
    }))
    .map(|shop| ShopSummary {
        top_products: vec![product],
        ..shop
    })
    .expect("The shop did not decode.")
}

#[test]
fn shop_bookmark_links_to_the_store() {
    let draft = build_shop_bookmark(&build_shop());
    assert_eq!(draft.kind, "shop");
    assert_eq!(draft.link.as_deref(), Some("https://glossier.com"));
    assert_eq!(
        draft.image_url.as_deref(),
        Some("https://cdn.example.com/p.png")
    );
}
