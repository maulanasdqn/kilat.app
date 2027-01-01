#![allow(clippy::unwrap_used)]

use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealAccountRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::discord::{
    DiscordRepository, DiscordRequest, DiscordStart, OldRequests, RequestDraft, RequestEnd,
    MOST_REQUESTS,
};
use uuid::Uuid;

async fn connect_rows() -> Option<SurrealAccountRepository> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    let store = store.expect("SurrealDB did not connect.");
    Some(SurrealAccountRepository::new(store))
}

fn build_request(person_id: Uuid, number: usize, days: i64) -> DiscordRequest {
    let draft = RequestDraft {
        text: format!("Beans {number}?"),
        link: format!("https://discord.com/channels/11/22/{number}"),
        server: Some("Coffee Makers Club".to_string()),
        channel: None,
        written_at: Utc::now(),
    };
    draft.build_request(person_id, Utc::now() - Duration::days(days))
}

#[tokio::test]
async fn save_request_one_time() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    let (old, new) = (build_request(first, 1, 1), build_request(first, 2, 0));
    let end = rows.save_request(first, &old).await.unwrap();
    assert_eq!(end, RequestEnd::Saved);
    rows.save_request(first, &new).await.unwrap();
    let end = rows.save_request(first, &old).await.unwrap();
    assert_eq!(end, RequestEnd::Known);
    let found = rows.list_requests(first).await.unwrap();
    let ids: Vec<_> = found.iter().map(|row| row.id).collect();
    assert_eq!(ids, [new.id, old.id]);
    assert_eq!(
        (found[0].channel.as_ref(), &found[0].text),
        (None, &new.text)
    );
    assert!(rows.list_requests(second).await.unwrap().is_empty());
    assert!(rows.find_request(second, old.id).await.unwrap().is_none());
    assert!(rows.find_request(first, old.id).await.unwrap().is_some());
}

#[tokio::test]
async fn remove_and_restore_request() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let person = Uuid::new_v4();
    let request = build_request(person, 1, 0);
    rows.save_request(person, &request).await.unwrap();
    let other = Uuid::new_v4();
    rows.set_removed(other, request.id, true).await.unwrap();
    rows.set_answered(other, request.id).await.unwrap();
    let found = rows.list_requests(person).await.unwrap();
    assert!(found[0].answered_at.is_none());
    rows.set_answered(person, request.id).await.unwrap();
    rows.set_removed(person, request.id, true).await.unwrap();
    assert!(rows.list_requests(person).await.unwrap().is_empty());
    rows.set_removed(person, request.id, false).await.unwrap();
    let found = rows.list_requests(person).await.unwrap();
    assert!(found[0].answered_at.is_some());
    rows.set_removed(person, request.id, true).await.unwrap();
    let end = rows.save_request(person, &request).await.unwrap();
    assert_eq!(end, RequestEnd::Saved);
    let found = rows.list_requests(person).await.unwrap();
    assert!(found[0].answered_at.is_none());
}

#[tokio::test]
async fn delete_old_rows() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let person = Uuid::new_v4();
    let (old, new) = (build_request(person, 1, 31), build_request(person, 2, 29));
    let removed = build_request(person, 3, 0);
    for request in [&old, &new, &removed] {
        rows.save_request(person, request).await.unwrap();
    }
    rows.set_removed(person, removed.id, true).await.unwrap();
    assert_eq!(rows.list_requests(person).await.unwrap().len(), 1);
    rows.delete_old_requests(OldRequests::build(Utc::now()))
        .await
        .unwrap();
    rows.set_removed(person, removed.id, false).await.unwrap();
    assert_eq!(rows.list_requests(person).await.unwrap().len(), 2);
    rows.set_removed(person, removed.id, true).await.unwrap();
    let later = Utc::now() + Duration::minutes(11);
    rows.delete_old_requests(OldRequests::build(later))
        .await
        .unwrap();
    rows.set_removed(person, removed.id, false).await.unwrap();
    let found = rows.list_requests(person).await.unwrap();
    assert_eq!(found.iter().map(|row| row.id).collect::<Vec<_>>(), [new.id]);
}

#[tokio::test]
async fn move_user_to_person() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    rows.save_user(first, "44").await.unwrap();
    rows.save_request(first, &build_request(first, 1, 0))
        .await
        .unwrap();
    rows.save_user(first, "44").await.unwrap();
    assert_eq!(rows.list_requests(first).await.unwrap().len(), 1);
    rows.save_user(second, "44").await.unwrap();
    assert_eq!(rows.find_person("44").await.unwrap(), Some(second));
    assert!(!rows.has_user(first).await.unwrap());
    assert!(rows.list_requests(first).await.unwrap().is_empty());
    rows.save_user(second, "45").await.unwrap();
    assert_eq!(rows.find_person("44").await.unwrap(), None);
    rows.delete_user(second).await.unwrap();
    assert!(!rows.has_user(second).await.unwrap());
}

#[tokio::test]
async fn take_start_one_time() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let build = |key: &str, person_id: Uuid| DiscordStart {
        key: key.to_string(),
        person_id,
        project_id: person_id,
        started_at: Utc::now(),
    };
    let person = Uuid::new_v4();
    rows.save_start(&build("one", person)).await.unwrap();
    rows.save_start(&build("two", person)).await.unwrap();
    assert!(rows.take_start("one").await.unwrap().is_none());
    let found = rows.take_start("two").await.unwrap().unwrap();
    assert_eq!((found.person_id, found.project_id), (person, person));
    assert!(rows.take_start("two").await.unwrap().is_none());
}

#[tokio::test]
async fn stop_at_full_list() {
    let Some(rows) = connect_rows().await else {
        return;
    };
    let person = Uuid::new_v4();
    for number in 0..MOST_REQUESTS {
        let request = build_request(person, number, 0);
        rows.save_request(person, &request).await.unwrap();
    }
    let last = build_request(person, MOST_REQUESTS, 0);
    let end = rows.save_request(person, &last).await.unwrap();
    assert_eq!(end, RequestEnd::Full);
}
