use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealShopRepository, SurrealStore};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::ProductDraft;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::{Shop, ShopDraft, ShopReader};
use kilat_core::domain::shop_list::{ShopFilter, ShopProductFilter, ShopProductSort, ShopSort};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

const PRODUCT_SHOP: &str = "glow.com";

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
        opened_at: None,
        stack: None,
    }
}

fn build_product(handle: &str, rank: Option<i32>, age_days: i64) -> ProductDraft {
    let shop = PRODUCT_SHOP;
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

fn build_list(per_page: i64) -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page,
    }
}

async fn create_shops(shops: &SurrealShopRepository, tenant_id: Uuid) -> Shop {
    let glow = shops
        .save_shop(tenant_id, &build_shop("glow.com", 3))
        .await
        .expect("Could not save the shop.");
    shops
        .save_shop(tenant_id, &build_shop("dull.com", 50))
        .await
        .expect("Could not save the shop.");
    for (handle, rank, age) in [
        ("old-hit", Some(1), 90),
        ("new-one", Some(2), 2),
        ("fresh", None, 1),
    ] {
        let product = build_product(handle, rank, age);
        shops
            .save_shop_product(&glow, &product)
            .await
            .expect("Could not save the product.");
    }
    glow
}

#[tokio::test]
async fn sort_shops_by_launches() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    create_shops(&shops, tenant_id).await;
    let by_launch = ShopFilter {
        list: build_list(10),
        country: None,
        sort: ShopSort::Launches,
        niche: None,
        opened_after: None,
        is_tracked_only: false,
        hidden_domains: Vec::new(),
        fit: None,
    };
    let page = shops
        .list_shops(ShopReader::build_single(tenant_id), &by_launch)
        .await
        .expect("Could not list the shops.");
    assert_eq!(page.total, 2);
    let first = &page.items[0];
    assert_eq!(first.shop.details.domain, "glow.com");
    assert_eq!(first.launch_count, 2);
    assert_eq!(first.ranked_count, 2);
    assert_eq!(first.top_products[0].title, "old-hit");
    let by_size = ShopFilter {
        sort: ShopSort::Products,
        ..by_launch
    };
    let sized = shops
        .list_shops(ShopReader::build_single(tenant_id), &by_size)
        .await
        .expect("Could not list the shops.");
    assert_eq!(sized.items[0].shop.details.domain, "dull.com");
}

fn build_filter(per_page: i64, sort: ShopProductSort) -> ShopProductFilter {
    ShopProductFilter {
        list: build_list(per_page),
        sort,
        since: None,
        has_all_colors: false,
    }
}

#[tokio::test]
async fn list_shop_products_paged() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let glow = create_shops(&shops, tenant_id).await;
    let newest = build_filter(2, ShopProductSort::Newest);
    let page = shops
        .list_shop_products(&glow, &newest)
        .await
        .expect("Could not list the shop products.");
    assert_eq!(page.total, 3);
    assert_eq!(page.items[0].details.title, "fresh");
    let ranked = build_filter(5, ShopProductSort::Rank);
    let ranks = shops
        .list_shop_products(&glow, &ranked)
        .await
        .expect("Could not list the shop products.");
    assert_eq!(ranks.items[0].details.title, "old-hit");
    let history = shops
        .list_shop_snapshots(tenant_id, glow.id)
        .await
        .expect("Could not list the shop history.");
    assert_eq!(history.len(), 1);
    let summary = shops
        .find_shop_summary(ShopReader::build_single(tenant_id), glow.id)
        .await
        .expect("Could not load the summary.");
    assert_eq!(summary.map(|row| row.launch_count), Some(2));
}

#[tokio::test]
async fn find_shops_by_name() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    create_shops(&shops, tenant_id).await;
    let searched = ShopFilter {
        list: ListFilter {
            search: Some("GLOW".into()),
            ..build_list(10)
        },
        country: Some("US".into()),
        sort: ShopSort::Recent,
        niche: None,
        opened_after: None,
        is_tracked_only: false,
        hidden_domains: Vec::new(),
        fit: None,
    };
    let page = shops
        .list_shops(ShopReader::build_single(tenant_id), &searched)
        .await
        .expect("Could not search the shops.");
    assert_eq!(page.total, 1);
}
