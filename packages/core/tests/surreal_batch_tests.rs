use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post_batch::{BatchIdea, BatchRepository, BatchRow, PostBatch};
use kilat_core::domain::post_lesson::PostOpening;
use serde_json::json;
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

fn build_batch(workspace_id: Uuid) -> PostBatch {
    let build_row = |title: &str| BatchRow {
        idea: BatchIdea {
            title: title.to_string(),
            opening: Some(PostOpening::Question),
            product_id: Some(Uuid::new_v4()),
            ..BatchIdea::default()
        },
        ..BatchRow::default()
    };
    PostBatch {
        workspace_id,
        person_id: Some(Uuid::new_v4()),
        rows: vec![build_row("Show the new mug"), build_row("Ask a question")],
        is_open: true,
        moved_at: Utc::now(),
        seen_at: None,
        weekly: None,
    }
}

#[tokio::test]
async fn open_one_batch() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store.clone());
    let owner = Uuid::new_v4();
    assert!(posts.find_batch(owner).await.unwrap().is_none());
    assert!(!posts.open_batch(owner, Utc::now()).await.unwrap());
    let batch = build_batch(owner);
    let (one, two) = tokio::join!(posts.start_batch(&batch), posts.start_batch(&batch));
    assert_eq!(
        [one.unwrap(), two.unwrap()]
            .iter()
            .filter(|is| **is)
            .count(),
        1
    );
    let row = BatchRow {
        post_id: Some(Uuid::new_v4()),
        ..batch.rows[1].clone()
    };
    posts.save_batch_row(owner, (1, &row)).await.unwrap();
    let seen_at = Utc::now();
    posts.save_batch_seen(owner, seen_at).await.unwrap();
    let saved = posts.find_batch(owner).await.unwrap().unwrap();
    assert_eq!(saved.rows, [batch.rows[0].clone(), row]);
    assert_eq!(saved.person_id, batch.person_id);
    assert!(saved.is_seen(seen_at - Duration::seconds(1)) && saved.is_running(Utc::now()));
    assert!(!posts.open_batch(owner, Utc::now()).await.unwrap());
    let later = Utc::now() + Duration::minutes(6);
    assert!(posts.open_batch(owner, later).await.unwrap());
    posts.close_batch(owner).await.unwrap();
    assert!(!posts.find_batch(owner).await.unwrap().unwrap().is_open);
    assert!(posts.start_batch(&build_batch(owner)).await.unwrap());
}

#[tokio::test]
async fn hide_ideas_for_good() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store.clone());
    let owner = Uuid::new_v4();
    for key in ["ad:1", "ad:1", "lesson:question"] {
        posts.hide_idea(owner, key).await.unwrap();
    }
    assert_eq!(posts.list_hidden_ideas(owner).await.unwrap().len(), 2);
    posts.restore_idea(owner, "ad:1").await.unwrap();
    let hidden = posts.list_hidden_ideas(owner).await.unwrap();
    assert_eq!(hidden, ["lesson:question"]);
    assert_eq!(
        posts.list_hidden_ideas(Uuid::new_v4()).await.unwrap().len(),
        0
    );
    let late = "UPDATE hidden_ideas SET hidden_at = time::now() - 400d";
    store.run(late, json!({})).await.unwrap();
    let hidden = posts.list_hidden_ideas(owner).await.unwrap();
    assert_eq!(hidden, ["lesson:question"]);
}
