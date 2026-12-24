use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::scene::SceneVideo;
use crate::domain::scene_port::SceneRepository;

const FIND: &str = "SELECT post_id, scenes, updated_at, post_words, file FROM type::record('post_videos', <uuid>$post_id) \
    WHERE workspace_id = $workspace_id";
const SAVE: &str = "UPSERT type::record('post_videos', <uuid>$video.post_id) SET \
    workspace_id = $workspace_id, post_id = $video.post_id, scenes = $video.scenes, \
    updated_at = $video.updated_at, post_words = $video.post_words WHERE !workspace_id OR workspace_id = $workspace_id \
    RETURN NONE";

pub struct SurrealSceneRepository {
    pub(super) store: SurrealStore,
}

impl SurrealSceneRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl SceneRepository for SurrealSceneRepository {
    async fn find_scenes(&self, workspace_id: Uuid, post_id: Uuid) -> Result<Option<SceneVideo>> {
        let vars = json!({ "workspace_id": workspace_id, "post_id": post_id });
        self.store.find_row(FIND, vars).await
    }

    async fn save_scenes(&self, workspace_id: Uuid, video: &SceneVideo) -> Result<()> {
        let vars = json!({ "workspace_id": workspace_id, "video": video });
        self.store.run(SAVE, vars).await
    }
}
