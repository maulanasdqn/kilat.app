use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use kilat_core::adapter::memory::{MemoryMediaStore, MemorySceneRepository};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::file_brand::FileBrand;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::media_port::MediaStore;
use kilat_core::domain::port::Result;
use kilat_core::domain::scene::{Scene, SceneVideo};
use kilat_core::domain::scene_port::{
    ScenePicture, SceneRendering, SceneRepository, VideoFileRepository,
};
use kilat_core::domain::video_file::{FileState, VideoFile};
use kilat_video::scene_maker::{MakerPorts, SceneMaker};
use uuid::Uuid;

const KEY: &str = "images/aaaa";

#[derive(Default)]
struct FakeRenderer {
    is_broken: AtomicBool,
}

#[async_trait]
impl SceneRendering for FakeRenderer {
    async fn render_scenes(
        &self,
        scenes: &[ScenePicture],
        _: Option<&FileBrand>,
    ) -> Result<Vec<u8>> {
        if self.is_broken.load(Ordering::Relaxed) {
            return Err(DomainError::Upstream("secret folder".to_string()));
        }
        let pictures = scenes.iter().filter_map(|row| row.picture.clone());
        Ok(pictures.flatten().collect())
    }
}

struct MakerWorld {
    files: Arc<MemorySceneRepository>,
    media: Arc<MemoryMediaStore>,
    renderer: Arc<FakeRenderer>,
    maker: SceneMaker,
    target: (Uuid, Uuid),
}

impl MakerWorld {
    async fn build() -> Self {
        let files = Arc::new(MemorySceneRepository::default());
        let media = Arc::new(MemoryMediaStore::default());
        let renderer = Arc::new(FakeRenderer::default());
        let ports = MakerPorts {
            files: files.clone(),
            media: media.clone(),
            renderer: renderer.clone(),
        };
        let world = Self {
            files,
            media,
            renderer,
            maker: SceneMaker::new(ports, Duration::from_millis(1)),
            target: (Uuid::new_v4(), Uuid::new_v4()),
        };
        world.start().await;
        world
    }

    async fn start(&self) {
        let key = KEY.to_string();
        let video = SceneVideo {
            post_id: self.target.1,
            scenes: vec![Scene::build("Fresh beans", Some(&key))],
            updated_at: Utc::now(),
            post_words: None,
            file: None,
        };
        let saved = self.files.save_scenes(self.target.0, &video).await;
        saved.expect("The scenes did not save.");
        let file = VideoFile::build(&video, None);
        let is_started = self.files.start_file(self.target, &file).await;
        assert!(is_started.expect("The file did not start."));
    }

    async fn save_picture(&self) {
        let object = MediaObject {
            bytes: vec![1, 2],
            content_type: "image/png".to_string(),
        };
        let saved = self.media.save_object(KEY, &object).await;
        saved.expect("The picture did not save.");
    }

    async fn build_file(&self) -> VideoFile {
        let is_made = self.maker.build_next().await;
        assert!(is_made.expect("The maker did not run."));
        let (workspace_id, post_id) = self.target;
        let found = self.files.find_scenes(workspace_id, post_id).await;
        let video = found.expect("The scenes did not load.");
        let file = video.and_then(|video| video.file);
        file.expect("The video has no file.")
    }
}

#[tokio::test]
async fn save_file_of_scenes() {
    let world = MakerWorld::build().await;
    world.save_picture().await;
    let file = world.build_file().await;
    assert_eq!(file.state, FileState::Ready);
    let key = file.key.expect("The file has no key.");
    let object = world.media.find_object(&key).await;
    let object = object.expect("The store did not answer.");
    assert_eq!(object.map(|object| object.bytes), Some(vec![1, 2]));
    let has_more = world.maker.build_next().await;
    assert!(!has_more.expect("The maker did not run."));
}

#[tokio::test]
async fn show_failed_file() {
    let world = MakerWorld::build().await;
    let file = world.build_file().await;
    assert_eq!(file.state, FileState::Failed);
    let problem = "kilat could not find a photo. Use a different photo.";
    assert_eq!(file.problem.as_deref(), Some(problem));
    world.save_picture().await;
    world.renderer.is_broken.store(true, Ordering::Relaxed);
    let next = VideoFile::build(
        &SceneVideo {
            post_id: world.target.1,
            scenes: file.scenes.clone(),
            updated_at: Utc::now(),
            post_words: None,
            file: None,
        },
        None,
    );
    let started = world.files.start_file(world.target, &next).await;
    assert!(started.expect("The file did not start."));
    let file = world.build_file().await;
    let problem = "kilat could not make this video. Try again.";
    assert_eq!(file.problem.as_deref(), Some(problem));
}
