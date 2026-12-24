use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealShopRepository, SurrealStore};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::shop::{ShopDraft, ShopReader, ShopTracking};
use kilat_core::domain::shop_list::{ShopFilter, ShopSort};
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

fn build_shop(domain: &str, niche: &str, age_days: i64) -> ShopDraft {
    ShopDraft {
        source: "shopify".into(),
        domain: domain.into(),
        name: domain.into(),
        currency: "USD".into(),
        country: Some("US".into()),
        description: None,
        product_count: Some(5),
        ship_country_count: None,
        niches: vec![niche.into(), "Gift".into()],
        opened_at: Some(Utc::now() - Duration::days(age_days)),
    }
}

fn build_filter(sort: ShopSort) -> ShopFilter {
    ShopFilter {
        list: ListFilter {
            source: None,
            search: None,
            page: 1,
            per_page: 10,
        },
        country: None,
        sort,
        niche: None,
        opened_after: None,
        is_tracked_only: false,
    }
}

#[tokio::test]
async fn keeps_tracked_shops_of_each_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let catalog_id = Uuid::new_v4();
    let first = ShopReader {
        catalog_id,
        workspace_id: Uuid::new_v4(),
    };
    let second = ShopReader {
        catalog_id,
        workspace_id: Uuid::new_v4(),
    };
    let shop = shops
        .save_shop(catalog_id, &build_shop("young.com", "Skincare", 30))
        .await
        .expect("Save failed.");
    for reader in [first, second] {
        shops
            .save_shop_tracking(&shop, reader.workspace_id, ShopTracking::Tracked)
            .await
            .expect("Track failed.");
    }
    let domains = shops.list_tracked_domains(catalog_id).await;
    assert_eq!(domains.expect("List failed."), ["young.com"]);
    shops
        .save_shop_tracking(&shop, second.workspace_id, ShopTracking::Untracked)
        .await
        .expect("Untrack failed.");
    let tracked_only = ShopFilter {
        is_tracked_only: true,
        ..build_filter(ShopSort::Recent)
    };
    let mine = shops.list_shops(first, &tracked_only).await;
    assert!(mine.expect("List failed.").items[0].shop.is_tracked);
    let other = shops.list_shops(second, &tracked_only).await;
    assert_eq!(other.expect("List failed.").total, 0);
    let count = shops.count_tracked_shops(first.workspace_id).await;
    assert_eq!(count.expect("Count failed."), 1);
}

#[tokio::test]
async fn moves_old_tracked_shops() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store.clone());
    let tenant_id = Uuid::new_v4();
    shops
        .save_shop(tenant_id, &build_shop("old.com", "Shoes", 900))
        .await
        .expect("Save failed.");
    let mark = "UPDATE shops SET is_tracked = true";
    store
        .run(mark, serde_json::Value::Null)
        .await
        .expect("Mark failed.");
    store.save_schema().await.expect("The schema failed.");
    store.save_schema().await.expect("The schema failed.");
    let count = shops.count_tracked_shops(tenant_id).await;
    assert_eq!(count.expect("Count failed."), 1);
}
