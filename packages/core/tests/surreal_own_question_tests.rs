use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealOwnQuestionRepository, SurrealStore};
use kilat_core::domain::own_question::{OwnQuestionRepository, OwnTopic};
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
async fn save_own_topics() {
    let Some(store) = connect_store().await else {
        return;
    };
    let rows = SurrealOwnQuestionRepository::new(store);
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    let country = "US".to_string();
    let build = |text: &str| OwnTopic::build(text, (Some(&country), &[])).unwrap();
    rows.save_topic(first, &build("Is decaf good?"))
        .await
        .unwrap();
    rows.save_topic(first, &build("Oat milk")).await.unwrap();
    rows.save_topic(first, &build("is DECAF good?"))
        .await
        .unwrap();
    rows.save_topic(second, &build("Tea")).await.unwrap();
    let found = rows.list_topics(first).await.unwrap();
    assert_eq!(found, [build("is DECAF good?"), build("Oat milk")]);
    rows.delete_old_topics(Utc::now() - Duration::days(1))
        .await
        .unwrap();
    assert_eq!(rows.list_topics(first).await.unwrap().len(), 2);
    rows.delete_old_topics(Utc::now() + Duration::days(1))
        .await
        .unwrap();
    assert!(rows.list_topics(first).await.unwrap().is_empty());
}

#[tokio::test]
async fn hide_text_for_workspace() {
    let Some(store) = connect_store().await else {
        return;
    };
    let rows = SurrealOwnQuestionRepository::new(store);
    let (first, second) = (Uuid::new_v4(), Uuid::new_v4());
    rows.hide_text(first, "Which  One?").await.unwrap();
    rows.hide_text(first, "Which one?").await.unwrap();
    assert_eq!(rows.list_hidden(first).await.unwrap(), ["which one?"]);
    assert!(rows.list_hidden(second).await.unwrap().is_empty());
    rows.show_text(first, "which one?").await.unwrap();
    assert!(rows.list_hidden(first).await.unwrap().is_empty());
}
