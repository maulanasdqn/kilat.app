use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_port::PostRepository;
use crate::domain::post_result::{ResultRepository, SavedNumbers};
use crate::domain::result_question::QuestionStop;

#[async_trait]
impl ResultRepository for MemoryPostRepository {
    async fn list_posted(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| !post.posted.is_empty());
        Ok(posts)
    }

    async fn list_numbers(&self, workspace_id: Uuid) -> Result<Vec<SavedNumbers>> {
        let rows = lock(&self.numbers);
        let own = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        Ok(own.map(|(_, saved)| saved.clone()).collect())
    }

    async fn save_numbers(&self, workspace_id: Uuid, saved: &SavedNumbers) -> Result<()> {
        let mut rows = lock(&self.numbers);
        rows.retain(|(_, old)| (old.post_id, &old.turn) != (saved.post_id, &saved.turn));
        rows.push((workspace_id, saved.clone()));
        Ok(())
    }

    async fn list_stops(&self, workspace_id: Uuid) -> Result<Vec<QuestionStop>> {
        let rows = lock(&self.stops);
        let own = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        Ok(own.map(|(_, stop)| stop.clone()).collect())
    }

    async fn save_stop(&self, workspace_id: Uuid, stop: &QuestionStop) -> Result<()> {
        let mut rows = lock(&self.stops);
        rows.retain(|(_, old)| (old.post_id, &old.turn) != (stop.post_id, &stop.turn));
        rows.push((workspace_id, stop.clone()));
        Ok(())
    }
}
