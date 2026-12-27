use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{ShopDraft, ShopReader};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_shop(domain: &str, product_count: i64) -> ShopDraft {
    ShopDraft {
        source: "shopify".into(),
        domain: domain.into(),
        name: domain.into(),
        currency: "USD".into(),
        country: Some("US".into()),
        description: None,
        product_count: Some(product_count),
        ship_country_count: None,
        niches: Vec::new(),
        opened_at: Some(Utc::now() - Duration::days(70)),
        stack: None,
    }
}

fn build_product(shop: &str, handle: &str, (rank, age_days): (Option<i32>, i64)) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{shop}/products/{handle}"),
        title: handle.into(),
        price: Some(age_days * 100),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some(shop.into()),
        image_url: None,
        description: None,
        sales_rank: rank,
        launched_at: Some(Utc::now() - Duration::days(age_days)),
        stock: ProductStock::default(),
    }
}

#[tokio::test]
async fn find_unknown_numbers_empty() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store.clone());
    let tenant_id = Uuid::new_v4();
    let reader = ShopReader::build_single(tenant_id);
    let draft = build_shop("new.com", 12);
    let shop = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("The shop did not save.");
    let first = shops.find_shop_summary(reader, shop.id).await;
    let first = first
        .expect("The search failed.")
        .expect("The test found no shop. Check the test setup.");
    assert_eq!((first.product_change, first.ad_count), (None, None));
    assert_eq!(first.age_days, Some(70));

    let past = "UPDATE shop_snapshots SET captured_at = time::now() - 5d, product_count = 9";
    store
        .run(past, serde_json::Value::Null)
        .await
        .expect("The old count did not save.");
    shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("The shop did not save.");
    let later = shops.find_shop_summary(reader, shop.id).await;
    let later = later
        .expect("The search failed.")
        .expect("The test found no shop. Check the test setup.");
    assert_eq!(later.product_change, Some(3));
}

#[tokio::test]
async fn hide_age_full_read() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store.clone());
    let tenant_id = Uuid::new_v4();
    let shop = shops
        .save_shop(tenant_id, &build_shop("big.com", 900))
        .await
        .expect("The shop did not save.");
    let fill = "FOR $index IN 0..250 { CREATE type::record('products', rand::uuid::v4()) SET shop_id = $shop_id, title = 'Serum', \
        currency = 'USD', source_url = '', price = 100 }";
    store
        .run(fill, serde_json::json!({ "shop_id": shop.id }))
        .await
        .expect("The products did not save.");
    let summary = shops
        .find_shop_summary(ShopReader::build_single(tenant_id), shop.id)
        .await;
    let summary = summary
        .expect("The search failed.")
        .expect("The test found no shop. Check the test setup.");
    assert_eq!(summary.age_days, None);
}

#[tokio::test]
async fn hide_gifts_in_lists() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store.clone());
    let products = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let shop = shops
        .save_shop(tenant_id, &build_shop("gift.com", 3))
        .await
        .expect("The shop did not save.");
    for (title, rank, age_days) in [("Mini Serum", 1, 0), ("E-Gift Card", 2, 9), ("Serum", 3, 9)] {
        let draft = build_product("gift.com", title, (Some(rank), age_days));
        shops
            .save_shop_product(&shop, &draft)
            .await
            .expect("The product did not save.");
    }
    let summary = shops
        .find_shop_summary(ShopReader::build_single(tenant_id), shop.id)
        .await;
    let top = summary
        .expect("The search failed.")
        .expect("The test found no shop. Check the test setup.");
    assert_eq!(top.top_products.len(), 1);
    assert_eq!(top.top_products[0].title, "Serum");
    let mut filter = ProductFilter::build_default(build_list());
    let sold = products.list_products(tenant_id, &filter).await;
    assert_eq!(sold.expect("The list failed.").total, 1);
    filter.sort = ProductSort::Newest;
    let newest = products.list_products(tenant_id, &filter).await;
    assert_eq!(newest.expect("The list failed.").total, 1);
}

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}
