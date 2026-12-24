use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealConfig, SurrealSearchRepository, SurrealStore,
};
use kilat_core::domain::brand_profile::{BrandDetails, BrandRepository};
use kilat_core::domain::brand_search::{SearchRepository, SearchState, SearchTopic};
use kilat_core::domain::brand_voice::{BrandVoice, SavedVoice};
use kilat_core::domain::port::Result;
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
async fn start_topic_search_once() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    let catalog_id = Uuid::new_v4();
    let build_topic = |country: &str| SearchTopic {
        product_type: "Coffee beans".into(),
        country: country.into(),
    };
    let topic = build_topic("US");
    assert!(searches.find_search(catalog_id, &topic).await?.is_none());
    assert!(searches.try_start_search(catalog_id, &topic).await?);
    assert!(!searches.try_start_search(catalog_id, &topic).await?);
    assert!(
        searches
            .try_start_search(catalog_id, &build_topic("DE"))
            .await?
    );
    let finish = (&topic, SearchState::Found);
    searches.save_search(catalog_id, finish).await?;
    let found = searches.find_search(catalog_id, &topic).await?;
    let found = found.expect("The search did not save.");
    assert_eq!(found.state, SearchState::Found);
    assert!(!searches.try_start_search(catalog_id, &topic).await?);
    Ok(())
}

#[tokio::test]
async fn count_reads_per_month() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    assert!(searches.try_take_read("2026-12", 2).await?);
    assert!(searches.try_take_read("2026-12", 2).await?);
    assert!(!searches.try_take_read("2026-12", 2).await?);
    assert!(searches.try_take_read("2027-01", 2).await?);
    Ok(())
}

#[tokio::test]
async fn save_voice_beside_details() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let brands = SurrealBrandRepository::new(store);
    let workspace_id = Uuid::new_v4();
    let voice = SavedVoice {
        website: "northbeam.example".into(),
        voice: BrandVoice {
            buyers: "People who make coffee at home".into(),
            tone: "Friendly".into(),
        },
    };
    brands.save_voice(workspace_id, &voice).await?;
    let details = BrandDetails {
        name: "Northbeam".into(),
        ..BrandDetails::default()
    };
    brands.save_details(workspace_id, &details).await?;
    brands.add_ad_search(workspace_id).await?;
    let brand = brands.find_brand(workspace_id).await?;
    assert_eq!((brand.voice, brand.ad_searches), (Some(voice), 1));
    assert_eq!(brand.details.name, "Northbeam");
    Ok(())
}
