use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMarketingRepository, SurrealShopRepository, SurrealStore,
};
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdSort, AdvertiserFilter, AdvertiserSort};
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
use kilat_core::domain::shop::{Shop, ShopDraft};
use kilat_core::domain::shop_port::ShopRepository;
use uuid::Uuid;

const VIDEO_URL: &str = "https://video.example/v.mp4";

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

fn build_ad(brand: &str, handle: &str, age_days: Option<i64>) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://www.facebook.com/ads/library/?id={handle}"),
        title: handle.into(),
        brand: Some(brand.into()),
        body: None,
        landing_url: Some(format!("https://www.{}.com/p", brand.to_lowercase())),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: None,
        started_at: age_days.map(|days| Utc::now() - Duration::days(days)),
        platforms: vec!["facebook".into()],
        call_to_action: Some("Shop now".into()),
    }
}

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

fn build_filter(sort: AdSort, media: AdMedia) -> AdFilter {
    AdFilter {
        list: build_list(),
        sort,
        media,
        domain: None,
    }
}

async fn create_shop_ads(store: &SurrealStore, tenant_id: Uuid) -> Shop {
    let shops = SurrealShopRepository::new(store.clone());
    let draft = ShopDraft {
        source: "shopify".into(),
        domain: "www.glow.com".into(),
        name: "Glow".into(),
        currency: "USD".into(),
        country: None,
        description: None,
        product_count: Some(1),
        ship_country_count: None,
        niches: Vec::new(),
        opened_at: None,
    };
    let shop = shops
        .save_shop(tenant_id, &draft)
        .await
        .expect("Could not save the shop.");
    let ads = SurrealMarketingRepository::new(store.clone());
    for draft in [
        AdDraft {
            video_url: Some(VIDEO_URL.to_string()),
            ..build_ad("Glow", "old", Some(40))
        },
        build_ad("Glow", "new", Some(2)),
        build_ad("Dull", "plain", None),
    ] {
        ads.save_ad(tenant_id, &draft)
            .await
            .expect("Could not save the ad.");
    }
    shop
}

#[tokio::test]
async fn filter_ads_link_shops() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let shop = create_shop_ads(&store, tenant_id).await;
    let ads = SurrealMarketingRepository::new(store);
    let running = ads
        .list_ads(tenant_id, &build_filter(AdSort::Running, AdMedia::All))
        .await;
    let page = running.expect("Could not list the ads.");
    assert_eq!(page.total, 3);
    assert_eq!(page.items[0].details.title, "old");
    assert_eq!(page.items[0].days_running, Some(40));
    assert_eq!(page.items[0].shop_id, Some(shop.id));
    assert_eq!(page.items[0].landing_domain.as_deref(), Some("glow.com"));
    let videos = ads
        .list_ads(tenant_id, &build_filter(AdSort::Recent, AdMedia::Video))
        .await;
    assert_eq!(videos.expect("Could not list the video ads.").total, 1);
    let by_domain = AdFilter {
        domain: Some("dull.com".into()),
        ..build_filter(AdSort::Newest, AdMedia::All)
    };
    assert_eq!(
        ads.list_ads(tenant_id, &by_domain)
            .await
            .expect("Could not list the ads for the domain.")
            .total,
        1
    );
}

#[tokio::test]
async fn list_advertiser_groups() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let shop = create_shop_ads(&store, tenant_id).await;
    let ads = SurrealMarketingRepository::new(store.clone());
    let filter = AdvertiserFilter {
        list: build_list(),
        sort: AdvertiserSort::Ads,
    };
    let page = ads
        .list_advertisers(tenant_id, &filter)
        .await
        .expect("Could not list the advertisers.");
    assert_eq!(page.total, 2);
    let glow = &page.items[0];
    assert_eq!(
        (glow.brand.as_str(), glow.ad_count, glow.video_count),
        ("Glow", 2, 1)
    );
    assert_eq!(glow.longest_days, Some(40));
    assert_eq!(glow.shop_id, Some(shop.id));
    let shops = SurrealShopRepository::new(store);
    let summary = shops
        .find_shop_summary(tenant_id, shop.id)
        .await
        .expect("Could not load the summary.");
    assert_eq!(summary.map(|row| row.ad_count), Some(2));
}
