use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::product_stock::ProductStock;
use kilat_core::domain::shop::ShopDraft;
use kilat_core::domain::shop_port::ShopRepository;
use kilat_core::domain::site_stack::SiteStack;
use uuid::Uuid;

const SHOP_DOMAIN: &str = "figures.com";

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect. Check KILAT_TEST_SURREAL_URL."))
}

fn build_shop(stack: Option<SiteStack>) -> ShopDraft {
    ShopDraft {
        source: "shopify".into(),
        domain: SHOP_DOMAIN.into(),
        name: "Figures".into(),
        currency: "USD".into(),
        country: None,
        description: None,
        product_count: Some(3),
        ship_country_count: None,
        niches: Vec::new(),
        opened_at: None,
        stack,
    }
}

fn build_product(handle: &str, price: i64, age_days: i64) -> ProductDraft {
    ProductDraft {
        source: "shopify".into(),
        source_url: format!("https://{SHOP_DOMAIN}/products/{handle}"),
        title: handle.into(),
        price: Some(price),
        currency: "USD".into(),
        sold_count: None,
        rating: None,
        shop_name: Some(SHOP_DOMAIN.into()),
        image_url: None,
        description: None,
        sales_rank: None,
        launched_at: Some(Utc::now() - Duration::days(age_days)),
        stock: ProductStock::default(),
    }
}

fn build_stack() -> SiteStack {
    SiteStack {
        theme: Some("Dawn".into()),
        apps: vec!["Klaviyo".into()],
        pixels: vec!["Meta".into()],
        socials: Vec::new(),
    }
}

#[tokio::test]
async fn load_figures_and_stack() {
    let Some(store) = connect_store().await else {
        return;
    };
    let shops = SurrealShopRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let shop = shops
        .save_shop(tenant_id, &build_shop(Some(build_stack())))
        .await;
    let shop = shop.expect("save_shop must save the first draft");
    for (handle, price, age_days) in [("a", 1000, 1), ("b", 3000, 2), ("c", 2000, 200)] {
        let product = build_product(handle, price, age_days);
        shops
            .save_shop_product(&shop, &product)
            .await
            .expect("save_shop_product must save");
    }
    let again = shops.save_shop(tenant_id, &build_shop(None)).await;
    let again = again.expect("save_shop must save the second draft");
    assert_eq!(again.details.stack, Some(build_stack()));
    let figures = shops
        .load_shop_figures(&shop)
        .await
        .expect("load_shop_figures must load");
    let prices = figures
        .prices
        .expect("three priced products must give a price spread");
    assert_eq!(
        (prices.lowest, prices.highest, prices.average),
        (1000, 3000, 2000)
    );
    let launched: i64 = figures.launch_weeks.iter().map(|week| week.count).sum();
    assert_eq!(launched, 2);
    assert!(figures.ad_weeks.is_empty() && figures.ads_since.is_none());
}

fn build_ad(title: &str, age_days: i64) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{title}"),
        title: title.into(),
        brand: Some("Figures".into()),
        body: Some(format!("{title} for your kitchen.")),
        landing_url: Some(format!("https://{SHOP_DOMAIN}/")),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: None,
        started_at: Some(Utc::now() - Duration::days(age_days)),
        platforms: Vec::new(),
        call_to_action: None,
        last_shown_at: None,
        countries: Vec::new(),
    }
}

#[tokio::test]
async fn start_at_first_ad() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let shops = SurrealShopRepository::new(store.clone());
    let shop = shops.save_shop(tenant_id, &build_shop(None)).await;
    let shop = shop.expect("save_shop must save the draft");
    let ads = SurrealMarketingRepository::new(store);
    for (title, age_days) in [("Old pan", 70), ("New pan", 0)] {
        let saved = ads.save_ad(tenant_id, &build_ad(title, age_days)).await;
        saved.expect("save_ad must save the ad");
    }
    let figures = shops.load_shop_figures(&shop).await;
    let figures = figures.expect("load_shop_figures must load");
    assert!(figures.ads_since.is_some());
    assert!((1..=2).contains(&figures.ad_weeks.len()));
    let live = figures.ad_weeks.last().map(|week| week.live_count);
    assert_eq!(live, Some(2));
}
