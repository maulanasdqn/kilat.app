use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::port::Result;
use crate::domain::scene::SceneVideo;
use crate::domain::scene_port::SceneRepository;

#[derive(Default)]
pub struct MemorySceneRepository {
    rows: Mutex<HashMap<(Uuid, Uuid), SceneVideo>>,
}

#[async_trait]
impl SceneRepository for MemorySceneRepository {
    async fn find_scenes(&self, workspace_id: Uuid, post_id: Uuid) -> Result<Option<SceneVideo>> {
        Ok(lock(&self.rows).get(&(workspace_id, post_id)).cloned())
    }

    async fn save_scenes(&self, workspace_id: Uuid, video: &SceneVideo) -> Result<()> {
        lock(&self.rows).insert((workspace_id, video.post_id), video.clone());
        Ok(())
    }
}
