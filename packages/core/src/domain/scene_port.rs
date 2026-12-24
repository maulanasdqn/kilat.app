use async_trait::async_trait;
use uuid::Uuid;

use super::port::Result;
use super::scene::SceneVideo;

#[async_trait]
pub trait SceneRepository: Send + Sync {
    async fn find_scenes(&self, workspace_id: Uuid, post_id: Uuid) -> Result<Option<SceneVideo>>;
    async fn save_scenes(&self, workspace_id: Uuid, video: &SceneVideo) -> Result<()>;
}
