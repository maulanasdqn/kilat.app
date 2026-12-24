use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealConfig, SurrealSearchRepository, SurrealStore,
};
use kilat_core::domain::brand_profile::{BrandDetails, BrandRepository};
use kilat_core::domain::port::Result;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::source_search::{SearchOutcome, SearchTopic, DAILY_PRIORITY, META_SOURCE};
use serde_json::{json, Value};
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
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

#[tokio::test]
async fn list_open_brands() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let brands = SurrealBrandRepository::new(store.clone());
    let (awake, asleep, shop_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let details = BrandDetails {
        product_types: vec!["Coffee beans".into()],
        own_words: vec!["ground coffee".into()],
        language: Some("en".into()),
        ..BrandDetails::default()
    };
    for id in [awake, asleep] {
        brands.save_countries(id, &["US".into()]).await?;
        brands.save_details(id, &details).await?;
        brands.save_visit(id).await?;
    }
    brands.save_followed_name(awake, "Harbor Roast").await?;
    let follow = "CREATE type::record('shops', <uuid>$shop_id) SET name = 'Mill Lane'; \
        CREATE shop_follows SET tenant_id = $awake, shop_id = $shop_id; \
        CREATE shop_follows SET tenant_id = $awake, shop_id = $gone; \
        UPDATE type::record('brands', <string>$asleep) SET opened_at = time::now() - 15d";
    let vars =
        json!({ "shop_id": shop_id, "awake": awake, "asleep": asleep, "gone": Uuid::new_v4() });
    store.run(follow, vars).await?;
    let found = brands.list_watched(Utc::now() - Duration::days(14)).await?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0], brands.find_watched(awake).await?);
    assert_eq!(found[0].follows, ["Harbor Roast", "Mill Lane"]);
    assert_eq!(found[0].product_types, ["Coffee beans"]);
    assert_eq!(found[0].list_first_topics()[0].word, "ground coffee");
    assert!(brands.find_brand(awake).await?.opened_at.is_some());
    brands.save_visit(Uuid::new_v4()).await?;
    store
        .run("UPDATE brands UNSET opened_at", Value::Null)
        .await?;
    let old = brands.list_watched(Utc::now() - Duration::days(14)).await?;
    assert_eq!(old.len(), 2);
    Ok(())
}

#[tokio::test]
async fn save_look_time() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store.clone());
    let (catalog_id, job_id) = (Uuid::new_v4(), Uuid::new_v4());
    let name = SearchTopic::build_for_name("Harbor Roast", "US");
    let word = SearchTopic::build(META_SOURCE, "Harbor Roast", Some("US"));
    let daily = (&name, DAILY_PRIORITY);
    assert!(searches.try_start_search(catalog_id, daily).await?);
    assert!(searches.find_search(catalog_id, &word).await?.is_none());
    searches
        .save_search_job(catalog_id, (&name, job_id))
        .await?;
    let tried = searches.find_search(catalog_id, &name).await?;
    let tried = tried.expect("The search did not save.");
    assert!(tried.tried_at.is_some() && tried.looked_at.is_none());
    let found = SearchOutcome::build_found(2);
    searches.save_outcome(job_id, &found).await?;
    let topics = [name.clone(), word];
    let looked = searches.list_searches(catalog_id, &topics).await?;
    assert_eq!(looked.len(), 1);
    assert!(looked[0].tried_at.is_none() && looked[0].looked_at.is_some());
    assert!(searches.try_start_search(catalog_id, daily).await?);
    let again = searches.list_searches(catalog_id, &topics).await?;
    assert_eq!(again[0].looked_at, looked[0].looked_at);
    let hour = Utc::now() - Duration::hours(1);
    assert_eq!(searches.list_started(catalog_id, hour).await?, [name]);
    let old = "UPDATE source_searches UNSET is_name, looked_at, tried_at";
    store.run(old, Value::Null).await?;
    let started = searches.list_started(catalog_id, hour).await?;
    assert!(started.len() == 1 && !started[0].is_name);
    assert_eq!(searches.list_searches(catalog_id, &topics).await?.len(), 1);
    assert!(searches
        .list_started(catalog_id, Utc::now())
        .await?
        .is_empty());
    Ok(())
}
