use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealSceneRepository, SurrealStore};
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::scene::{Scene, SceneVideo};
use kilat_core::domain::scene_port::{SceneRepository, VideoFileRepository};
use kilat_core::domain::video_file::{FileState, VideoFile};
use uuid::Uuid;

const KEY: &str = "videos/a.mp4";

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

async fn save_video(repo: &SurrealSceneRepository, owner: Uuid) -> SceneVideo {
    let video = SceneVideo {
        post_id: Uuid::new_v4(),
        scenes: vec![Scene::build("Fresh beans", None)],
        updated_at: Utc::now(),
        post_words: None,
        file: None,
    };
    let saved = repo.save_scenes(owner, &video).await;
    saved.expect("The scenes did not save.");
    video
}

fn build_brand_file(video: &SceneVideo) -> VideoFile {
    VideoFile {
        brand: Some(FileBrand {
            name: "Northbeam".to_string(),
            address: None,
            color: Some([122, 74, 32]),
        }),
        ..VideoFile::build(video, None)
    }
}

#[tokio::test]
async fn save_file_of_video() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealSceneRepository::new(store);
    let owner = Uuid::new_v4();
    let video = save_video(&repo, owner).await;
    let file = build_brand_file(&video);
    let target = (owner, video.post_id);
    for (target, wanted) in [
        ((Uuid::new_v4(), video.post_id), false),
        (target, true),
        (target, false),
    ] {
        let started = repo.start_file(target, &file).await;
        assert_eq!(started.expect("The file did not start."), wanted);
    }
    let now = Utc::now();
    let claimed = repo.claim_file(now).await.expect("No claim came.");
    let claimed = claimed.expect("No file waits.");
    assert_eq!(claimed.file.state, FileState::Running);
    assert_eq!(claimed.file.brand, file.brand);
    assert_eq!((claimed.workspace_id, claimed.file.tries), (owner, 1));
    let again = repo.claim_file(now).await.expect("No claim came.");
    assert_eq!(again, None);
    let late = repo.claim_file(now + Duration::minutes(9)).await;
    let late = late.expect("No claim came.").expect("No file is late.");
    assert_eq!(late.file.tries, 2);
    let end = file.build_end(Ok(KEY.to_string()));
    let is_saved = repo.save_file_end(video.post_id, &end).await;
    assert!(is_saved.expect("The end did not save."));
    let found = repo.find_scenes(owner, video.post_id).await;
    let found = found.expect("The scenes did not load.");
    assert!(found.is_some_and(|video| video.is_file_current()));
}

#[tokio::test]
async fn list_news_of_files() {
    let Some(store) = connect_store().await else {
        return;
    };
    let repo = SurrealSceneRepository::new(store);
    let owner = Uuid::new_v4();
    let usual = repo.load_usual_seconds().await;
    assert_eq!(usual.expect("No time came."), None);
    let mut files = Vec::new();
    for _ in 0..2 {
        let video = save_video(&repo, owner).await;
        let file = VideoFile::build(&video, None);
        let started = repo.start_file((owner, video.post_id), &file).await;
        assert!(started.expect("The file did not start."));
        files.push((video.post_id, file));
    }
    let before = repo.count_before(files[1].1.asked_at).await;
    assert_eq!(before.expect("No count came."), 1);
    let claimed = repo.claim_file(Utc::now()).await.expect("No claim came.");
    let first = claimed.expect("No file waits.");
    assert_eq!(first.post_id, files[0].0);
    let end = first.file.build_end(Ok(KEY.to_string()));
    let saved = repo.save_file_end(first.post_id, &end).await;
    assert!(saved.expect("The end did not save."));
    let usual = repo.load_usual_seconds().await;
    assert_eq!(usual.expect("No time came."), Some(1));
    let news = repo.list_news(owner).await;
    assert_eq!(news.expect("No news came.").len(), 2);
    let early = repo.take_untold(Utc::now() - Duration::minutes(1)).await;
    assert!(early.expect("No letters came.").is_empty());
    for count in [1, 0] {
        let told = repo.take_untold(Utc::now() + Duration::minutes(1)).await;
        assert_eq!(told.expect("No letters came.").len(), count);
    }
    let seen = repo.save_seen(owner, first.post_id).await;
    seen.expect("The view did not save.");
    let news = repo.list_news(owner).await;
    assert_eq!(news.expect("No news came.").len(), 1);
}
