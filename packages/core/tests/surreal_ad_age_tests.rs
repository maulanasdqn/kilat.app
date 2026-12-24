use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    save_stale_cards, SurrealConfig, SurrealMarketingRepository, SurrealStore,
};
use kilat_core::domain::ad_list::{AdFilter, AdMedia, AdSort, AdvertiserFilter, AdvertiserSort};
use kilat_core::domain::brand_follow::BrandScope;
use kilat_core::domain::list_page::ListFilter;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing_port::MarketingRepository;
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

fn build_ad(title: &str, age_days: i64) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{title}"),
        title: title.into(),
        brand: Some(title.into()),
        body: Some("Try it for 30 days.".into()),
        landing_url: None,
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

fn build_list() -> ListFilter {
    ListFilter {
        source: None,
        search: None,
        page: 1,
        per_page: 10,
    }
}

async fn create_ads(store: &SurrealStore, tenant_id: Uuid) -> SurrealMarketingRepository {
    let ads = SurrealMarketingRepository::new(store.clone());
    let empty = AdDraft {
        body: None,
        ..build_ad("empty", 900)
    };
    for draft in [build_ad("ended", 214), build_ad("live", 120), empty] {
        ads.save_ad(tenant_id, &draft)
            .await
            .expect("The ad did not save.");
    }
    let past = "UPDATE ads SET last_seen_at = time::now() - 100d WHERE title = 'ended'";
    store
        .run(past, serde_json::Value::Null)
        .await
        .expect("The last day did not save.");
    store
        .run("DELETE ad_cards", serde_json::Value::Null)
        .await
        .expect("The cards did not go away.");
    let cards = save_stale_cards(store).await;
    cards.expect("The cards did not save.");
    ads
}

#[tokio::test]
async fn count_days_to_check() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let ads = create_ads(&store, tenant_id).await;
    let filter = AdFilter {
        list: build_list(),
        sort: AdSort::Running,
        media: AdMedia::All,
        domain: None,
        brand: None,
        min_days: None,
        shop_domains: None,
        product: None,
        countries: Vec::new(),
        fit: None,
    };
    let page = ads.list_ads(tenant_id, &filter).await;
    let found: Vec<(String, Option<i64>, Option<i64>)> = page
        .expect("The list failed.")
        .items
        .into_iter()
        .map(|ad| (ad.details.title, ad.days_running, ad.days_since_seen))
        .collect();
    assert_eq!(
        found,
        [
            ("live".to_string(), Some(120), Some(0)),
            ("ended".to_string(), Some(114), Some(100)),
            ("empty".to_string(), Some(900), Some(0)),
        ]
    );
}

#[tokio::test]
async fn list_advertiser_last_check() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let ads = create_ads(&store, tenant_id).await;
    let mut list = build_list();
    list.search = Some("ended".into());
    let filter = AdvertiserFilter {
        list,
        sort: AdvertiserSort::Running,
        countries: Vec::new(),
        scope: BrandScope::default(),
    };
    let page = ads.list_advertisers(tenant_id, &filter).await;
    let page = page.expect("The list failed.");
    assert_eq!(page.items[0].longest_days, Some(114));
    let quiet_days = (Utc::now() - page.items[0].last_seen_at).num_days();
    assert_eq!(quiet_days, 100);
}

#[tokio::test]
async fn save_updates_last_day() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let ads = create_ads(&store, tenant_id).await;
    let again = ads.save_ad(tenant_id, &build_ad("ended", 214)).await;
    let seen = again.expect("The ad did not save.").last_seen_at;
    assert!(seen.is_some_and(|day| Utc::now() - day < Duration::minutes(1)));
}

#[tokio::test]
async fn filter_long_to_check() {
    let Some(store) = connect_store().await else {
        return;
    };
    let tenant_id = Uuid::new_v4();
    let ads = create_ads(&store, tenant_id).await;
    let filter = AdFilter {
        list: build_list(),
        sort: AdSort::Newest,
        media: AdMedia::All,
        domain: None,
        brand: None,
        min_days: Some(120),
        shop_domains: None,
        product: None,
        countries: Vec::new(),
        fit: None,
    };
    let page = ads.list_ads(tenant_id, &filter).await;
    let page = page.expect("The list failed.");
    assert_eq!(page.total, 2);
    assert_eq!(page.items[0].details.title, "live");
    let found = ads.find_ad(tenant_id, page.items[0].id).await;
    let ad = found
        .expect("The read failed.")
        .expect("The ad is missing.");
    assert_eq!(ad.days_running, Some(120));
    let technique = ads.find_ad_technique(tenant_id, ad.id).await;
    assert!(technique.expect("The read failed.").is_none());
}
