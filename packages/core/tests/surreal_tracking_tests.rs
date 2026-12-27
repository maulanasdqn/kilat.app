use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealShopRepository, SurrealStore};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::shop::{Shop, ShopDraft, ShopReader, ShopTracking};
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
        stack: None,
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
        hidden_domains: Vec::new(),
        fit: None,
    }
}

async fn count_shops(shops: &SurrealShopRepository, tenant_id: Uuid, filter: &ShopFilter) -> i64 {
    shops
        .list_shops(ShopReader::build_single(tenant_id), filter)
        .await
        .expect("Could not list the shops.")
        .total
}

async fn save_test_shops(shops: &SurrealShopRepository, tenant_id: Uuid) -> Shop {
    shops
        .save_shop(tenant_id, &build_shop("old.com", "Shoes", 900))
        .await
        .expect("Could not save the old shop.");
    shops
        .save_shop(tenant_id, &build_shop("young.com", "Skincare", 30))
        .await
        .expect("Could not save the young shop.")
}

async fn list_domains(shops: &SurrealShopRepository, tenant_id: Uuid) -> Vec<String> {
    shops
        .list_tracked_domains(tenant_id)
        .await
        .expect("Could not list the tracked domains.")
}

#[tokio::test]
async fn save_keeps_tracking() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let young = save_test_shops(&shops, tenant_id).await;
    let tracked = shops
        .save_shop_tracking(&young, tenant_id, ShopTracking::Tracked)
        .await
        .expect("Could not track the shop.");
    assert!(tracked.is_tracked);
    save_test_shops(&shops, tenant_id).await;
    let again = shops
        .find_shop_summary(ShopReader::build_single(tenant_id), young.id)
        .await
        .expect("Could not find the young shop.")
        .expect("The young shop is missing.");
    assert!(again.shop.is_tracked);
    assert_eq!(list_domains(&shops, tenant_id).await, ["young.com"]);
    shops
        .save_shop_tracking(&young, tenant_id, ShopTracking::Untracked)
        .await
        .expect("Could not untrack the shop.");
    assert_eq!(list_domains(&shops, tenant_id).await, Vec::<String>::new());
}

#[tokio::test]
async fn list_filters_shops() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let young = save_test_shops(&shops, tenant_id).await;
    shops
        .save_shop_tracking(&young, tenant_id, ShopTracking::Tracked)
        .await
        .expect("Could not track the shop.");
    let tracked_only = ShopFilter {
        is_tracked_only: true,
        fit: None,
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(count_shops(&shops, tenant_id, &tracked_only).await, 1);
    let by_niche = ShopFilter {
        niche: Some("Shoes".into()),
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(count_shops(&shops, tenant_id, &by_niche).await, 1);
    let young_only = ShopFilter {
        opened_after: Some(Utc::now() - Duration::days(365)),
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(count_shops(&shops, tenant_id, &young_only).await, 1);
    let newest = shops
        .list_shops(
            ShopReader::build_single(tenant_id),
            &build_filter(ShopSort::Newest),
        )
        .await
        .expect("Could not list the newest shops.");
    assert_eq!(newest.items[0].shop.details.domain, "young.com");
    assert_eq!(newest.items[0].age_days, Some(30));
}
