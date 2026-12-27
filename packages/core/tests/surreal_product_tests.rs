use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealMarketingRepository, SurrealStore};
use kilat_core::domain::list_page::{ItemPage, ListFilter};
use kilat_core::domain::marketing::{Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::{ProductFilter, ProductSort};
use kilat_core::domain::product_stock::ProductStock;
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

fn build_product(title: &str, price: i64, age_days: Option<i64>) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://shop.test/{title}"),
        title: title.into(),
        price: Some(price),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some("Glow".into()),
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: age_days.map(|days| Utc::now() - Duration::days(days)),
        stock: ProductStock::default(),
    }
}

fn build_filter(sort: ProductSort) -> ProductFilter {
    let list = ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    };
    ProductFilter {
        sort,
        ..ProductFilter::build_default(list)
    }
}

fn read_titles(items: &[Product]) -> Vec<String> {
    items.iter().map(|row| row.details.title.clone()).collect()
}

async fn list_test_products(
    marketing: &SurrealMarketingRepository,
    tenant_id: Uuid,
    filter: &ProductFilter,
) -> ItemPage<Product> {
    marketing
        .list_products(tenant_id, filter)
        .await
        .expect("Could not list the products.")
}

async fn save_test_products(marketing: &SurrealMarketingRepository, tenant_id: Uuid) {
    for (title, price, age) in [
        ("old", 30, Some(400)),
        ("new", 10, Some(5)),
        ("unknown", 20, None),
    ] {
        marketing
            .save_product(tenant_id, &build_product(title, price, age))
            .await
            .expect("Could not save the product.");
    }
}

#[tokio::test]
async fn list_sorts_products() {
    let Some(store) = connect_store().await else {
        return;
    };
    let marketing = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    save_test_products(&marketing, tenant_id).await;
    let newest =
        list_test_products(&marketing, tenant_id, &build_filter(ProductSort::Newest)).await;
    assert_eq!(read_titles(&newest.items), ["new", "old", "unknown"]);
    assert_eq!(newest.items[0].age_days, Some(5));
    let cheap =
        list_test_products(&marketing, tenant_id, &build_filter(ProductSort::PriceLow)).await;
    assert_eq!(read_titles(&cheap.items), ["new", "unknown", "old"]);
    let costly =
        list_test_products(&marketing, tenant_id, &build_filter(ProductSort::PriceHigh)).await;
    assert_eq!(read_titles(&costly.items)[0], "old");
    let recent = ProductFilter {
        launched_after: Some(Utc::now() - Duration::days(30)),
        ..build_filter(ProductSort::Sold)
    };
    let page = list_test_products(&marketing, tenant_id, &recent).await;
    assert_eq!(
        (page.total, read_titles(&page.items)),
        (1, vec!["new".to_string()])
    );
}
