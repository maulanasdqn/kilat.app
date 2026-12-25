use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::file_brand::FileBrand;
use super::port::Result;
use super::scene::{Scene, SceneVideo};
use super::video_file::{FileEnd, OwnedFile, VideoFile};

#[derive(Debug, Clone)]
pub struct ScenePicture {
    pub scene: Scene,
    pub picture: Option<Vec<u8>>,
}

#[async_trait]
pub trait SceneRepository: Send + Sync {
    async fn find_scenes(&self, workspace_id: Uuid, post_id: Uuid) -> Result<Option<SceneVideo>>;
    async fn save_scenes(&self, workspace_id: Uuid, video: &SceneVideo) -> Result<()>;
}

#[async_trait]
pub trait VideoFileRepository: Send + Sync {
    async fn start_file(&self, target: (Uuid, Uuid), file: &VideoFile) -> Result<bool>;
    async fn claim_file(&self, now: DateTime<Utc>) -> Result<Option<OwnedFile>>;
    async fn save_file_end(&self, post_id: Uuid, end: &FileEnd) -> Result<bool>;
    async fn load_usual_seconds(&self) -> Result<Option<i64>>;
    async fn count_before(&self, asked_at: DateTime<Utc>) -> Result<i64>;
    async fn list_news(&self, workspace_id: Uuid) -> Result<Vec<OwnedFile>>;
    async fn save_seen(&self, workspace_id: Uuid, post_id: Uuid) -> Result<()>;
    async fn take_untold(&self, before: DateTime<Utc>) -> Result<Vec<OwnedFile>>;
}

#[async_trait]
pub trait SceneRendering: Send + Sync {
    async fn render_scenes(
        &self,
        scenes: &[ScenePicture],
        brand: Option<&FileBrand>,
    ) -> Result<Vec<u8>>;
}
