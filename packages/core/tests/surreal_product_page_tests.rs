use kilat_core::adapter::surreal::{SurrealConfig, SurrealMarketingRepository, SurrealStore};
use kilat_core::domain::ad_list::AdFilter;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{AdDraft, Product, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_change::build_product_link;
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

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

fn build_product(title: &str, price: Option<i64>, currency: &str) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://harbor.example/products/{title}"),
        title: title.into(),
        price,
        currency: currency.into(),
        sold_count: None,
        rating: None,
        shop_name: Some("Harbor".into()),
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: None,
        stock: ProductStock::default(),
    }
}

fn build_ad(id: usize, landing: &str) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{id}"),
        title: format!("Ad {id}"),
        brand: Some("Harbor".into()),
        body: None,
        landing_url: Some(landing.into()),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: None,
        started_at: None,
        platforms: Vec::new(),
        call_to_action: None,
        last_shown_at: None,
        countries: Vec::new(),
    }
}

async fn save_products(repository: &SurrealMarketingRepository, tenant_id: Uuid) -> Vec<Product> {
    let mut saved = Vec::new();
    for (title, price, currency) in [
        ("mug", Some(6_000), "USD"),
        ("bowl", Some(2_500), "USD"),
        ("sticker", Some(9_000), "IDR"),
        ("free-gift", Some(0), "USD"),
    ] {
        let draft = build_product(title, price, currency);
        let product = repository.save_product(tenant_id, &draft).await;
        saved.push(product.expect("The save failed."));
    }
    saved
}

#[tokio::test]
async fn sort_prices_one_currency() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repository = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    save_products(&repository, tenant_id).await;
    let codes = repository
        .list_currencies(tenant_id, &ProductFilter::build_default(build_list()))
        .await;
    assert_eq!(codes.expect("The list failed."), ["USD", "IDR"]);
    let read_first = async |late_currency: Option<String>| {
        let filter = ProductFilter {
            sort: ProductSort::PriceHigh,
            late_currency,
            ..ProductFilter::build_default(build_list())
        };
        let page = repository.list_products(tenant_id, &filter).await;
        page.expect("The list failed.")
            .items
            .swap_remove(0)
            .details
            .currency
    };
    assert_eq!(read_first(None).await, "IDR");
    assert_eq!(read_first(Some("IDR".to_string())).await, "USD");
    let filter = ProductFilter {
        sort: ProductSort::PriceHigh,
        currency: Some("USD".into()),
        ..ProductFilter::build_default(build_list())
    };
    let page = repository.list_products(tenant_id, &filter).await;
    let items = page.expect("The list failed.").items;
    let titles: Vec<&str> = items.iter().map(|row| row.details.title.as_str()).collect();
    assert_eq!(titles, ["mug", "bowl"]);
}

#[tokio::test]
async fn find_ads_of_product() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repository = SurrealMarketingRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let products = save_products(&repository, tenant_id).await;
    let link = build_product_link(&products[0]).expect("The product has no link.");
    let landings = [
        "https://harbor.example/products/mug",
        "https://www.harbor.example/collections/new/products/Mug/?utm_source=ad",
        "https://harbor.example/products/mug#top",
        "https://harbor.example/products/mug-large",
        "https://harbor.example/",
        "https://other.example/products/mug",
    ];
    for (id, landing) in landings.iter().enumerate() {
        let draft = build_ad(id, landing);
        let saved = repository.save_ad(tenant_id, &draft).await;
        saved.expect("The save failed.");
    }
    let expected = landings.iter().filter(|url| link.is_match(Some(url)));
    let expected = i64::try_from(expected.count()).expect("The count is too large.");
    let filter = AdFilter {
        product: Some(link.clone()),
        ..AdFilter::build_default(build_list())
    };
    let page = repository.list_ads(tenant_id, &filter).await;
    assert_eq!((page.expect("The list failed.").total, expected), (3, 3));
}
