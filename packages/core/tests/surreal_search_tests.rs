use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealBrandRepository, SurrealConfig, SurrealSearchRepository, SurrealStore,
};
use kilat_core::domain::brand_profile::{BrandDetails, BrandRepository};
use kilat_core::domain::brand_subject::SubjectWords;
use kilat_core::domain::brand_voice::{BrandVoice, SavedVoice};
use kilat_core::domain::port::Result;
use kilat_core::domain::post_picture::PostPicture;
use kilat_core::domain::search_port::SearchRepository;
use kilat_core::domain::site_read::SiteRead;
use kilat_core::domain::source_search::{
    SearchOutcome, SearchState, SearchTopic, SearchVisit, DAILY_PRIORITY, META_SOURCE,
    PERSON_PRIORITY,
};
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

fn build_topic(country: &str) -> SearchTopic {
    SearchTopic::build(META_SOURCE, "Coffee beans", Some(country))
}

#[tokio::test]
async fn start_topic_search_once() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    let catalog_id = Uuid::new_v4();
    let topic = build_topic("US");
    assert!(searches.find_search(catalog_id, &topic).await?.is_none());
    let daily = (&topic, DAILY_PRIORITY);
    assert!(searches.try_start_search(catalog_id, daily).await?);
    assert!(!searches.try_start_search(catalog_id, daily).await?);
    let first = searches.find_search(catalog_id, &topic).await?;
    let first = first.expect("The first search is in the list.");
    assert!(first.tried_at.is_some() && !first.has_earlier_read());
    let person = (&topic, PERSON_PRIORITY);
    assert!(searches.try_start_search(catalog_id, person).await?);
    assert!(!searches.try_start_search(catalog_id, person).await?);
    let other = build_topic("DE");
    assert!(
        searches
            .try_start_search(catalog_id, (&other, PERSON_PRIORITY))
            .await?
    );
    searches.delete_search(catalog_id, &topic).await?;
    assert!(searches.find_search(catalog_id, &topic).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn save_outcome_of_job() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    let (catalog_id, job_id) = (Uuid::new_v4(), Uuid::new_v4());
    let topic = build_topic("US");
    let start = (&topic, PERSON_PRIORITY);
    searches.try_start_search(catalog_id, start).await?;
    searches
        .save_search_job(catalog_id, (&topic, job_id))
        .await?;
    let waiting = SearchOutcome::build_failed(Some(Duration::minutes(10)), Utc::now());
    searches.save_outcome(job_id, &waiting).await?;
    let found = searches.find_job_search(job_id).await?;
    let found = found.expect("The search has no job.");
    assert_eq!(found.state, SearchState::Waiting);
    assert_eq!(found.next_try_at, waiting.next_try_at);
    let failed = SearchOutcome::build_failed(None, Utc::now());
    searches.save_outcome(job_id, &failed).await?;
    assert_eq!(searches.list_failed(catalog_id).await?.len(), 1);
    let shop_id = Uuid::new_v4();
    let outcome = SearchOutcome::build_shop(shop_id, 3);
    searches.save_outcome(job_id, &outcome).await?;
    let found = searches.find_search(catalog_id, &topic).await?;
    let found = found.expect("The search did not save.");
    assert_eq!((found.row_count, found.shop_id), (3, Some(shop_id)));
    assert!(searches.list_failed(catalog_id).await?.is_empty());
    assert!(searches.find_job_search(Uuid::new_v4()).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn list_last_visits() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    let workspace_id = Uuid::new_v4();
    for word in ["tea", "coffee", "tea"] {
        let visit = SearchVisit {
            word: word.into(),
            country: "US".into(),
        };
        searches.save_visit(workspace_id, &visit).await?;
    }
    let visits = searches.list_visits(workspace_id, 5).await?;
    let words: Vec<&str> = visits.iter().map(|visit| visit.word.as_str()).collect();
    assert_eq!(words, ["tea", "coffee"]);
    assert!(searches.list_visits(Uuid::new_v4(), 5).await?.is_empty());
    Ok(())
}

#[tokio::test]
async fn count_reads_per_month() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let searches = SurrealSearchRepository::new(store);
    assert!(searches.try_take_slot("2026-12", 2).await?);
    assert!(searches.try_take_slot("2026-12", 2).await?);
    assert!(!searches.try_take_slot("2026-12", 2).await?);
    assert_eq!(searches.count_slots("2026-12").await?, 2);
    assert_eq!(searches.count_slots("2020-01").await?, 0);
    assert!(searches.try_take_slot("2027-01", 2).await?);
    Ok(())
}

#[tokio::test]
async fn save_subject_beside_pictures() -> Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let brands = SurrealBrandRepository::new(store);
    let id = Uuid::new_v4();
    for key in ["one", "two", "one", "three"] {
        brands.save_subject_picture(id, key).await?;
    }
    let site = [PostPicture::build_linked("https://cdn.example/a.jpg")];
    brands.save_site_pictures(id, &site).await?;
    let words = SubjectWords {
        text: "Our budget app".into(),
        price: "$4.99 a month".into(),
        example: String::new(),
    };
    brands.save_subject(id, &words).await?;
    brands.save_details(id, &BrandDetails::default()).await?;
    let subject = brands.find_brand(id).await?.subject;
    assert_eq!(subject.pictures, ["three", "one", "two"]);
    assert_eq!(subject.site_pictures, site);
    assert_eq!(subject.words, words);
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
            ..BrandVoice::default()
        },
    };
    brands.save_voice(workspace_id, &voice).await?;
    let details = BrandDetails {
        name: "Northbeam".into(),
        ..BrandDetails::default()
    };
    brands.save_details(workspace_id, &details).await?;
    brands.add_ad_search(workspace_id).await?;
    let read = SiteRead::build("northbeam.example");
    brands.save_site_read(workspace_id, Some(&read)).await?;
    let brand = brands.find_brand(workspace_id).await?;
    assert_eq!(brand.site_read, Some(read));
    brands.save_site_read(workspace_id, None).await?;
    let brand = brands.find_brand(workspace_id).await?;
    assert_eq!(brand.site_read, None);
    assert_eq!((brand.voice, brand.ad_searches), (Some(voice), 1));
    assert_eq!(brand.details.name, "Northbeam");
    Ok(())
}
