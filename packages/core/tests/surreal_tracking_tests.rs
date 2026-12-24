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
async fn tracks_shops_and_filters_them() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let young = shops
        .save_shop(tenant_id, &build_shop("young.com", "Skincare", 30))
        .await
        .expect("Save failed.");
    shops
        .save_shop(tenant_id, &build_shop("old.com", "Shoes", 900))
        .await
        .expect("Save failed.");
    let tracked = shops
        .save_shop_tracking(&young, tenant_id, ShopTracking::Tracked)
        .await
        .expect("Track failed.");
    assert!(tracked.is_tracked);
    shops
        .save_shop(tenant_id, &build_shop("young.com", "Skincare", 30))
        .await
        .expect("Save failed.");
    let again = shops
        .find_shop_summary(ShopReader::build_single(tenant_id), young.id)
        .await
        .expect("Find failed.")
        .expect("The shop is missing.");
    assert!(again.shop.is_tracked);
    assert_eq!(
        shops
            .list_tracked_domains(tenant_id)
            .await
            .expect("List failed."),
        ["young.com"]
    );
    let tracked_only = ShopFilter {
        is_tracked_only: true,
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(
        shops
            .list_shops(ShopReader::build_single(tenant_id), &tracked_only)
            .await
            .expect("List failed.")
            .total,
        1
    );
    let by_niche = ShopFilter {
        niche: Some("Shoes".into()),
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(
        shops
            .list_shops(ShopReader::build_single(tenant_id), &by_niche)
            .await
            .expect("List failed.")
            .total,
        1
    );
    let young_only = ShopFilter {
        opened_after: Some(Utc::now() - Duration::days(365)),
        ..build_filter(ShopSort::Recent)
    };
    assert_eq!(
        shops
            .list_shops(ShopReader::build_single(tenant_id), &young_only)
            .await
            .expect("List failed.")
            .total,
        1
    );
    let newest = shops
        .list_shops(
            ShopReader::build_single(tenant_id),
            &build_filter(ShopSort::Newest),
        )
        .await
        .expect("List failed.");
    assert_eq!(newest.items[0].shop.details.domain, "young.com");
    assert_eq!(newest.items[0].age_days, Some(30));
    shops
        .save_shop_tracking(&young, tenant_id, ShopTracking::Untracked)
        .await
        .expect("Untrack failed.");
    let domains = shops
        .list_tracked_domains(tenant_id)
        .await
        .expect("List failed.");
    assert_eq!(domains, Vec::<String>::new());
}
