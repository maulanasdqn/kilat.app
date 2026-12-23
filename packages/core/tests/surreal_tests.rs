use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealJobRepository, SurrealMarketingRepository, SurrealShopRepository,
    SurrealStore, SurrealTenantRepository,
};
use kilat_core::domain::entity::{ScrapeJobRequest, TenantPlan};
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::port::{JobRepository, TenantRepository};
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop::ShopDraft;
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

fn build_product(url: &str, sold: i64) -> ProductDraft {
    ProductDraft {
        source: "tokopedia".into(),
        source_url: url.into(),
        title: format!("Serum {sold}"),
        price: Some(50_000),
        currency: "IDR".into(),
        sold_count: Some(sold),
        rating: None,
        shop_name: None,
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: None,
    }
}

#[tokio::test]
async fn saves_and_finds_tenants() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenants = SurrealTenantRepository::new(store);
    let tenant = tenants
        .create("a@test.dev", TenantPlan::Pro)
        .await
        .expect("Create failed.");
    let found = tenants
        .find_by_api_key(&tenant.api_key)
        .await
        .expect("Find failed.");
    assert_eq!(found.map(|row| row.id), Some(tenant.id));
    tenants
        .set_limits(tenant.id, 99, 3)
        .await
        .expect("Limits failed.");
    let updated = tenants
        .find_by_id(tenant.id)
        .await
        .expect("Find failed.")
        .expect("No tenant.");
    assert_eq!(updated.rate_limit_rpm, 99);
    let duplicate = tenants.create("a@test.dev", TenantPlan::Free).await;
    assert!(duplicate.is_err());
    assert!(tenants.set_active(Uuid::new_v4(), false).await.is_err());
}

#[tokio::test]
async fn runs_job_lifecycle() {
    let Some(store) = connect_store().await else {
        return;
    };
    let jobs = SurrealJobRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let request: ScrapeJobRequest =
        serde_json::from_value(serde_json::json!({ "url": "https://example.com" }))
            .expect("Request did not parse.");
    let job = jobs
        .create(tenant_id, &request, 5, 2, None)
        .await
        .expect("Create failed.");
    assert_eq!(job.status, JobStatus::Pending);
    jobs.set_running(job.id, None, "chrome")
        .await
        .expect("Running failed.");
    assert_eq!(
        jobs.count_running_for_tenant(tenant_id)
            .await
            .expect("Count failed."),
        1
    );
    let listed = jobs
        .list_all(Some(JobStatus::Running), None, 10, 0)
        .await
        .expect("List failed.");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].attempts, 1);
    assert_eq!(
        jobs.count_by_tenant(tenant_id, None)
            .await
            .expect("Count failed."),
        1
    );
    jobs.delete(job.id).await.expect("Delete failed.");
    assert!(jobs
        .find_by_id(job.id)
        .await
        .expect("Find failed.")
        .is_none());
}

#[tokio::test]
async fn upserts_products_with_snapshots() {
    let Some(store) = connect_store().await else {
        return;
    };
    let marketing = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let first = marketing
        .save_product(tenant_id, &build_product("https://x/1", 10))
        .await
        .expect("Save failed.");
    let again = marketing
        .save_product(tenant_id, &build_product("https://x/1", 15))
        .await
        .expect("Save failed.");
    marketing
        .save_product(tenant_id, &build_product("https://x/2", 99))
        .await
        .expect("Save failed.");
    assert_eq!(first.id, again.id);
    let history = marketing
        .list_snapshots(tenant_id, first.id)
        .await
        .expect("History failed.");
    assert_eq!(history.len(), 2);
    let filter = ListFilter {
        source: None,
        search: Some("SERUM 1".into()),
        page: 1,
        per_page: 10,
    };
    let page = marketing
        .list_products(tenant_id, &ProductFilter::build_default(filter.clone()))
        .await
        .expect("Page failed.");
    assert_eq!(page.total, 1);
    let all = ListFilter {
        source: Some("tokopedia".into()),
        search: None,
        page: 1,
        per_page: 1,
    };
    let first_page = marketing
        .list_products(tenant_id, &ProductFilter::build_default(all.clone()))
        .await
        .expect("Page failed.");
    assert_eq!(first_page.total, 2);
    assert_eq!(first_page.items[0].details.sold_count, Some(99));
}

#[tokio::test]
async fn saves_shop_products() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let draft = ShopDraft {
        source: "shopify".into(),
        domain: "www.example.com".into(),
        name: "Example".into(),
        currency: "USD".into(),
        country: Some("US".into()),
        description: None,
        product_count: Some(3),
        ship_country_count: Some(2),
        niches: Vec::new(),
        opened_at: None,
    };
    let tenant_id = Uuid::new_v4();
    let shop = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("Shop failed.");
    let again = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("Shop failed.");
    assert_eq!(shop.id, again.id);
    let mut product = build_product("https://www.example.com/products/a", 0);
    product.launched_at = Some(chrono::Utc::now());
    let saved = shops
        .save_shop_product(&shop, &product)
        .await
        .expect("Product failed.");
    assert_eq!(saved.shop_id, Some(shop.id));
    assert!(saved.details.launched_at.is_some());
    let found = shops
        .find_shop(tenant_id, shop.id)
        .await
        .expect("Find failed.");
    assert_eq!(
        found.map(|row| row.details.name),
        Some("Example".to_string())
    );
}
