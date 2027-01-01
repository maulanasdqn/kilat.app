#[allow(dead_code)]
mod ad_shelf;

use ad_shelf::{connect_shelf, AdShelf};
use kilat_core::adapter::surreal::SurrealShopRepository;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop_port::ShopRepository;

const DOMAIN: &str = "harbor.example";

fn build_product(name: &str) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{DOMAIN}/products/{name}"),
        title: name.into(),
        price: Some(2100),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: None,
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: None,
        stock: ProductStock::default(),
    }
}

async fn save_shelf_shop(shelf: &AdShelf) {
    let shops = SurrealShopRepository::new(shelf.store.clone());
    let draft = serde_json::from_value(serde_json::json!({
        "source": "shopify", "domain": DOMAIN, "name": "Harbor", "currency": "USD", "niches": [],
    }));
    let draft = draft.expect("The test shop did not parse.");
    let shop = shops.save_shop(shelf.tenant_id, &draft).await;
    let shop = shop.expect("The shop did not save.");
    for name in ["mug-large", "mug", "bowl"] {
        let saved = shops.save_shop_product(&shop, &build_product(name)).await;
        saved.expect("The product did not save.");
    }
}

async fn find_title(shelf: &AdShelf, landing: &str) -> Option<String> {
    let mut ad = AdDraft::build_empty("meta_ads", &format!("https://ads.example/?to={landing}"));
    ad.landing_url = Some(landing.to_string());
    let saved = shelf.ads.save_ad(shelf.tenant_id, &ad).await;
    let id = saved.expect("The ad did not save.").id;
    let found = shelf.ads.find_ad(shelf.tenant_id, id).await;
    let found = found.expect("The ad did not load.");
    let found = found.expect("The saved ad is not in the database.");
    let product = shelf.ads.find_ad_product(&found).await;
    let product = product.expect("The product did not load.");
    product.map(|product| product.details.title)
}

#[tokio::test]
async fn find_product_of_ad() {
    let Some(shelf) = connect_shelf().await else {
        return;
    };
    save_shelf_shop(&shelf).await;
    let cases = [
        (
            "https://www.harbor.example/collections/new/products/Mug/?utm_source=ad",
            Some("mug"),
        ),
        (
            "https://harbor.example/products/mug-large#top",
            Some("mug-large"),
        ),
        ("https://harbor.example/products/cup", None),
        ("https://harbor.example/", None),
        ("https://other.example/products/mug", None),
    ];
    for (landing, expected) in cases {
        let title = find_title(&shelf, landing).await;
        assert_eq!(title.as_deref(), expected, "{landing}");
    }
}
