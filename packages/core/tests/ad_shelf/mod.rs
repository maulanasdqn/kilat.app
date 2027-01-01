use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{
    save_stale_cards, SurrealConfig, SurrealMarketingRepository, SurrealStore,
};
use kilat_core::domain::ad_list::{AdFilter, AdSort};
use kilat_core::domain::list_page::{ItemPage, ListFilter};
use kilat_core::domain::marketing::{Ad, AdDraft};
use kilat_core::domain::marketing_port::MarketingRepository;
use serde_json::Value;
use uuid::Uuid;

pub const LIST: ListFilter = ListFilter {
    source: None,
    search: None,
    page: 1,
    per_page: 10,
};

pub struct AdShelf {
    #[allow(dead_code)]
    pub store: SurrealStore,
    pub ads: SurrealMarketingRepository,
    pub tenant_id: Uuid,
}

pub async fn connect_shelf() -> Option<AdShelf> {
    let database = format!("run_{}", Uuid::new_v4().simple());
    connect_named_shelf(database, Uuid::new_v4()).await
}

pub async fn connect_named_shelf(database: String, tenant_id: Uuid) -> Option<AdShelf> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database,
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config)
        .await
        .expect("SurrealDB did not connect.");
    Some(AdShelf {
        ads: SurrealMarketingRepository::new(store.clone()),
        store,
        tenant_id,
    })
}

pub fn build_day(age_days: i64) -> DateTime<Utc> {
    Utc::now() - Duration::days(age_days)
}

pub fn build_ad(brand: &str, handle: usize, body: &str) -> AdDraft {
    AdDraft {
        source: "meta_ads".into(),
        source_url: format!("https://ads.example/{brand}/{handle}"),
        title: format!("{brand} beans"),
        brand: Some(brand.into()),
        body: Some(body.into()).filter(|text: &String| !text.is_empty()),
        landing_url: Some(format!("https://{brand}.example/shop")),
        video_url: None,
        industry: None,
        objective: None,
        like_count: None,
        click_rate: None,
        image_url: Some(format!("https://img.example/{handle}.jpg?sign={handle}")),
        started_at: Some(build_day(10)),
        platforms: Vec::new(),
        call_to_action: None,
        last_shown_at: None,
        countries: Vec::new(),
    }
}

impl AdShelf {
    pub async fn save(&self, draft: &AdDraft) -> Ad {
        let saved = self.ads.save_ad(self.tenant_id, draft).await;
        saved.expect("The ad did not save. Read the SurrealDB error.")
    }

    pub async fn list(&self, filter: AdFilter) -> ItemPage<Ad> {
        let page = self.ads.list_ads(self.tenant_id, &filter).await;
        page.expect("The list did not load. Read the SurrealDB error.")
    }

    #[allow(dead_code)]
    pub async fn find(&self, ids: &[Uuid]) -> Vec<Ad> {
        let found = self.ads.find_ads(self.tenant_id, ids).await;
        found.expect("The ads did not load. Read the SurrealDB error.")
    }

    #[allow(dead_code)]
    pub async fn update(&self, query: &str) {
        let changed = self.store.run(query, Value::Null).await;
        changed.expect("The change did not save. Read the SurrealDB error.");
        let removed = self.store.run("DELETE ad_cards", Value::Null).await;
        removed.expect("The cards did not go away. Read the SurrealDB error.");
        let cards = save_stale_cards(&self.store).await;
        cards.expect("The cards did not save. Read the SurrealDB error.");
    }
}

pub fn build_running() -> AdFilter {
    AdFilter {
        sort: AdSort::Running,
        ..AdFilter::build_default(LIST)
    }
}
