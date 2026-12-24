use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealJobRepository, SurrealMarketingRepository, SurrealShopRepository,
    SurrealStore,
};
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::list_page::{ItemPage, ListFilter};
use kilat_core::domain::marketing::{Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::port::JobRepository;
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

fn build_request() -> ScrapeJobRequest {
    serde_json::from_value(serde_json::json!({ "url": "https://example.com" }))
        .expect("The test job request did not parse.")
}

#[tokio::test]
async fn create_runs_job_lifecycle() {
    let Some(store) = connect_store().await else {
        return;
    };
    let jobs = SurrealJobRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let request = build_request();
    let job = jobs
        .create(tenant_id, &request, 5, 2, None)
        .await
        .expect("Could not create the job.");
    assert_eq!(job.status, JobStatus::Pending);
    jobs.set_running(job.id, None, "chrome")
        .await
        .expect("Could not set the job to running.");
    let running = jobs
        .count_running_for_tenant(tenant_id)
        .await
        .expect("Could not count the running jobs.");
    assert_eq!(running, 1);
    let listed = jobs
        .list_all(Some(JobStatus::Running), None, 10, 0)
        .await
        .expect("Could not list the jobs.");
    assert_eq!((listed.len(), listed[0].attempts), (1, 1));
    let total = jobs
        .count_by_tenant(tenant_id, None)
        .await
        .expect("Could not count the jobs.");
    assert_eq!(total, 1);
    jobs.delete(job.id)
        .await
        .expect("Could not delete the job.");
    let found = jobs
        .find_by_id(job.id)
        .await
        .expect("Could not find the job.");
    assert!(found.is_none());
}

async fn save_test_product(
    marketing: &SurrealMarketingRepository,
    tenant_id: Uuid,
    draft: &ProductDraft,
) -> Product {
    marketing
        .save_product(tenant_id, draft)
        .await
        .expect("Could not save the product.")
}

async fn list_test_products(
    marketing: &SurrealMarketingRepository,
    tenant_id: Uuid,
    list: ListFilter,
) -> ItemPage<Product> {
    marketing
        .list_products(tenant_id, &ProductFilter::build_default(list))
        .await
        .expect("Could not list the products.")
}

#[tokio::test]
async fn save_upserts_products() {
    let Some(store) = connect_store().await else {
        return;
    };
    let marketing = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let first = save_test_product(&marketing, tenant_id, &build_product("https://x/1", 10)).await;
    let again = save_test_product(&marketing, tenant_id, &build_product("https://x/1", 15)).await;
    save_test_product(&marketing, tenant_id, &build_product("https://x/2", 99)).await;
    assert_eq!(first.id, again.id);
    let history = marketing
        .list_snapshots(tenant_id, first.id)
        .await
        .expect("Could not list the snapshots.");
    assert_eq!(history.len(), 2);
    let by_search = ListFilter {
        source: None,
        search: Some("SERUM 1".into()),
        page: 1,
        per_page: 10,
    };
    assert_eq!(
        list_test_products(&marketing, tenant_id, by_search)
            .await
            .total,
        1
    );
    let by_source = ListFilter {
        source: Some("tokopedia".into()),
        search: None,
        page: 1,
        per_page: 1,
    };
    let first_page = list_test_products(&marketing, tenant_id, by_source).await;
    assert_eq!(first_page.total, 2);
    assert_eq!(first_page.items[0].details.sold_count, Some(99));
}

fn build_shop() -> ShopDraft {
    ShopDraft {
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
    }
}

#[tokio::test]
async fn save_links_shop_products() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let draft = build_shop();
    let shop = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("Could not save the shop.");
    let again = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("Could not save the shop again.");
    assert_eq!(shop.id, again.id);
    let mut product = build_product("https://www.example.com/products/a", 0);
    product.launched_at = Some(chrono::Utc::now());
    let saved = shops
        .save_shop_product(&shop, &product)
        .await
        .expect("Could not save the shop product.");
    assert_eq!(saved.shop_id, Some(shop.id));
    assert!(saved.details.launched_at.is_some());
    let found = shops
        .find_shop(tenant_id, shop.id)
        .await
        .expect("Could not find the shop.");
    assert_eq!(
        found.map(|row| row.details.name),
        Some("Example".to_string())
    );
}
