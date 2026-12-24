use chrono::Utc;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealSceneRepository, SurrealStore};
use kilat_core::domain::scene::{Scene, SceneVideo};
use kilat_core::domain::scene_port::SceneRepository;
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
async fn save_scenes_of_post() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealSceneRepository::new(store);
    let (owner, other) = (Uuid::new_v4(), Uuid::new_v4());
    let mut video = SceneVideo {
        post_id: Uuid::new_v4(),
        scenes: vec![Scene::build("Fresh beans", None)],
        updated_at: Utc::now(),
        post_words: None,
        file: None,
    };
    let missing = repo.find_scenes(owner, video.post_id).await;
    assert_eq!(missing.expect("The table did not answer."), None);
    for words in ["Our beans", "Your beans"] {
        video.scenes[0].words = words.to_string();
        let saved = repo.save_scenes(owner, &video).await;
        saved.expect("The scenes did not save.");
    }
    let found = repo.find_scenes(owner, video.post_id).await;
    assert_eq!(
        found.expect("The table did not answer."),
        Some(video.clone())
    );
    let hidden = repo.find_scenes(other, video.post_id).await;
    assert_eq!(hidden.expect("The table did not answer."), None);
}
