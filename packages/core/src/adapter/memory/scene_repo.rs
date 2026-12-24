use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::port::Result;
use crate::domain::scene::SceneVideo;
use crate::domain::scene_port::SceneRepository;

#[derive(Default)]
pub struct MemorySceneRepository {
    pub(super) rows: Mutex<HashMap<(Uuid, Uuid), SceneVideo>>,
    pub(super) told: Mutex<HashSet<Uuid>>,
}

#[async_trait]
impl SceneRepository for MemorySceneRepository {
    async fn find_scenes(&self, workspace_id: Uuid, post_id: Uuid) -> Result<Option<SceneVideo>> {
        Ok(lock(&self.rows).get(&(workspace_id, post_id)).cloned())
    }

    async fn save_scenes(&self, workspace_id: Uuid, video: &SceneVideo) -> Result<()> {
        let mut rows = lock(&self.rows);
        let key = (workspace_id, video.post_id);
        let file = rows.get(&key).and_then(|old| old.file.clone());
        let video = video.clone();
        rows.insert(key, SceneVideo { file, ..video });
        Ok(())
    }
}
