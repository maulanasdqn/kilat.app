use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealConfig, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::brand_profile::BrandRepository;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::shop::{list_domain_forms, Shop, ShopDraft, ShopReader, ShopTracking};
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

fn build_readers(catalog_id: Uuid) -> (ShopReader, ShopReader) {
    let first = ShopReader {
        catalog_id,
        workspace_id: Uuid::new_v4(),
    };
    let second = ShopReader {
        catalog_id,
        workspace_id: Uuid::new_v4(),
    };
    (first, second)
}

async fn save_tracked_shop(
    shops: &SurrealShopRepository,
    catalog_id: Uuid,
    readers: [ShopReader; 2],
) -> Shop {
    let shop = shops
        .save_shop(catalog_id, &build_shop("young.com", "Skincare", 30))
        .await
        .expect("Could not save the test rows.");
    for reader in readers {
        shops
            .save_shop_tracking(&shop, reader.workspace_id, ShopTracking::Tracked)
            .await
            .expect("Could not track the test shop.");
    }
    shop
}

async fn assert_young_shop_found(shops: &SurrealShopRepository, first: ShopReader) {
    let catalog_id = first.catalog_id;
    for (name, count) in [(" YOUNG.com", 1), ("young", 0)] {
        let named = shops.list_named_shops(catalog_id, &[name.into()]).await;
        assert_eq!(named.expect("Could not list the test rows.").len(), count);
    }
    let found = shops.find_shop_domain(catalog_id, "www.young.com").await;
    assert!(found.expect("Could not read the test shop.").is_some());
    let others = ShopFilter {
        hidden_domains: list_domain_forms("www.young.com"),
        ..build_filter(ShopSort::Recent)
    };
    let others = shops.list_shops(first, &others).await;
    assert_eq!(others.expect("Could not list the test rows.").total, 0);
}

#[tokio::test]
async fn save_tracking_per_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let catalog_id = Uuid::new_v4();
    let (first, second) = build_readers(catalog_id);
    let shop = save_tracked_shop(&shops, catalog_id, [first, second]).await;
    let domains = shops.list_tracked_domains(catalog_id).await;
    assert_eq!(
        domains.expect("Could not list the test rows."),
        ["young.com"]
    );
    shops
        .save_shop_tracking(&shop, second.workspace_id, ShopTracking::Untracked)
        .await
        .expect("Could not untrack the test shop.");
    let tracked_only = ShopFilter {
        is_tracked_only: true,
        ..build_filter(ShopSort::Recent)
    };
    let mine = shops.list_shops(first, &tracked_only).await;
    assert!(
        mine.expect("Could not list the test rows.").items[0]
            .shop
            .is_tracked
    );
    let other = shops.list_shops(second, &tracked_only).await;
    assert_eq!(other.expect("Could not list the test rows.").total, 0);
    assert_young_shop_found(&shops, first).await;
    let ids = shops.list_tracked_ids(first.workspace_id).await;
    assert_eq!(ids.expect("Could not list the test rows.").len(), 1);
}

#[tokio::test]
async fn move_old_tracked_shops() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store.clone());
    let tenant_id = Uuid::new_v4();
    shops
        .save_shop(tenant_id, &build_shop("old.com", "Shoes", 900))
        .await
        .expect("Could not save the test rows.");
    let mark = "UPDATE shops SET is_tracked = true";
    store
        .run(mark, serde_json::Value::Null)
        .await
        .expect("Could not mark the test shop.");
    store.save_schema().await.expect("The schema failed.");
    store.save_schema().await.expect("The schema failed.");
    let ids = shops.list_tracked_ids(tenant_id).await;
    assert_eq!(ids.expect("Could not list the test rows.").len(), 1);
}

#[tokio::test]
async fn save_wishes_per_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let brands = SurrealBrandRepository::new(store.clone());
    let workspace_id = Uuid::new_v4();
    for domain in ["mill.example", "harbor.example", "mill.example"] {
        let saved = brands.save_wish(workspace_id, domain).await;
        saved.expect("Could not save the test rows.");
    }
    let list = |id: Uuid| brands.list_wishes(id);
    let mut found = list(workspace_id).await.expect("Could not read the rows.");
    found.sort();
    assert_eq!(found, ["harbor.example", "mill.example"]);
    let other = list(Uuid::new_v4())
        .await
        .expect("Could not read the rows.");
    assert!(other.is_empty());
    let awake = brands.list_all_wishes(Utc::now() - Duration::days(1)).await;
    let mut awake = awake.expect("Could not read the rows.");
    awake.sort();
    assert_eq!(awake, ["harbor.example", "mill.example"]);
    let asleep = brands.list_all_wishes(Utc::now() + Duration::days(1)).await;
    assert!(asleep.expect("Could not read the rows.").is_empty());
    let deleted = brands.delete_wish(workspace_id, "mill.example").await;
    deleted.expect("Could not delete the row.");
    let found = list(workspace_id).await.expect("Could not read the rows.");
    assert_eq!(found, ["harbor.example"]);
}
