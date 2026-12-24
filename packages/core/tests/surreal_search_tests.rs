use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdSort};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop::{ShopDraft, ShopReader};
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

fn build_ad(brand: &str, body: &str) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{brand}"),
        title: "Try it".into(),
        brand: Some(brand.into()),
        body: Some(body.into()),
        landing_url: Some(format!("https://{brand}.example/offer")),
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

fn build_shop(name: &str, product_count: i64) -> ShopDraft {
    ShopDraft {
        source: "shopify".into(),
        domain: format!("www.{name}.example"),
        name: name.into(),
        currency: "USD".into(),
        country: None,
        description: None,
        product_count: Some(product_count),
        ship_country_count: None,
        niches: Vec::new(),
        opened_at: None,
    }
}

fn build_product(shop: &str) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{shop}.example/products/filter"),
        title: "Paper Filter".into(),
        price: Some(900),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some(shop.into()),
        image_url: None,
        description: None,
        sales_rank: Some(1),
        launched_at: None,
    }
}

fn build_list(search: &str) -> ListFilter {
    ListFilter {
        source: None,
        search: Some(search.to_string()),
        page: 1,
        per_page: 10,
    }
}

#[tokio::test]
async fn finds_words_in_any_order() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let repository = SurrealMarketingRepository::new(store);
    let ad = build_ad("harbor", "Your beans are 6 months OLD");
    repository
        .save_ad(tenant_id, &ad)
        .await
        .expect("The ad did not save.");
    repository
        .save_product(tenant_id, &build_product("harbor"))
        .await
        .expect("The product did not save.");
    for (search, count) in [("beans old", 1), ("old harbor", 1), ("old tea", 0)] {
        let filter = AdFilter {
            list: build_list(search),
            sort: AdSort::default(),
            media: AdMedia::default(),
            domain: None,
            brand: None,
            min_days: None,
            shop_domains: None,
            product: None,
            countries: Vec::new(),
            fit: None,
        };
        let page = repository
            .list_ads(tenant_id, &filter)
            .await
            .expect("The ads did not load.");
        assert_eq!(page.total, count, "{search}");
    }
    let filter = ProductFilter::build_default(build_list("filter harbor"));
    let page = repository
        .list_products(tenant_id, &filter)
        .await
        .expect("The products did not load.");
    assert_eq!(page.total, 1);
}

#[tokio::test]
async fn puts_shops_with_many_ads_first() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let shops = SurrealShopRepository::new(store.clone());
    for draft in [build_shop("quiet", 90), build_shop("harbor", 10)] {
        shops
            .save_shop(tenant_id, &draft)
            .await
            .expect("The shop did not save.");
    }
    SurrealMarketingRepository::new(store)
        .save_ad(tenant_id, &build_ad("harbor", "Fresh"))
        .await
        .expect("The ad did not save.");
    for (sort, first) in [(ShopSort::Ads, "harbor"), (ShopSort::Products, "quiet")] {
        let filter = ShopFilter {
            list: build_list("example"),
            country: None,
            sort,
            niche: None,
            opened_after: None,
            is_tracked_only: false,
        };
        let page = shops
            .list_shops(ShopReader::build_single(tenant_id), &filter)
            .await
            .expect("The shops did not load.");
        assert_eq!(page.total, 2);
        assert_eq!(page.items[0].shop.details.name, first);
    }
}
