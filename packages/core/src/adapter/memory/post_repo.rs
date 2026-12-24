use std::cmp::Reverse;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::port::Result;
use crate::domain::post::{Post, PostDraft, PostState, PostWords};
use crate::domain::post_port::PostRepository;

#[derive(Default)]
pub struct MemoryPostRepository {
    posts: Mutex<Vec<(Uuid, Post)>>,
    deleted: Mutex<Vec<(Uuid, DateTime<Utc>)>>,
}

#[async_trait]
impl PostRepository for MemoryPostRepository {
    async fn create_post(&self, workspace_id: Uuid, draft: &PostDraft) -> Result<Post> {
        let post = Post {
            id: Uuid::new_v4(),
            ad_id: draft.ad_id,
            idea: draft.idea.clone(),
            product: draft.product.clone(),
            language: draft.language.clone(),
            state: PostState::Writing,
            problem: None,
            words: PostWords::default(),
            claims: Vec::new(),
            before: None,
            proofs: Vec::new(),
            change_count: 0,
            started_at: Utc::now(),
            used_at: None,
            created_at: Utc::now(),
        };
        lock(&self.posts).push((workspace_id, post.clone()));
        Ok(post)
    }

    async fn find_post(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Post>> {
        let rows = self.list_posts(workspace_id).await?;
        Ok(rows.into_iter().find(|post| post.id == id))
    }

    async fn list_posts(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let rows = lock(&self.posts);
        let owned = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        let mut posts: Vec<Post> = owned.map(|(_, post)| post.clone()).collect();
        posts.sort_by_key(|post| Reverse(post.created_at));
        Ok(posts)
    }

    async fn count_posts(&self, workspace_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let now = Utc::now();
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| {
            let is_running = post.state == PostState::Writing && !post.is_late(now);
            post.created_at >= since && (is_running || !post.words.is_empty())
        });
        let deleted = lock(&self.deleted);
        let is_counted = |row: &&(Uuid, DateTime<Utc>)| row.0 == workspace_id && row.1 >= since;
        let count = posts.len() + deleted.iter().filter(is_counted).count();
        Ok(i64::try_from(count).unwrap_or(i64::MAX))
    }

    async fn save_post(&self, post: &Post) -> Result<()> {
        let mut rows = lock(&self.posts);
        if let Some(row) = rows.iter_mut().find(|(_, row)| row.id == post.id) {
            row.1 = post.clone();
        }
        Ok(())
    }

    async fn delete_post(&self, workspace_id: Uuid, id: Uuid) -> Result<()> {
        let mut rows = lock(&self.posts);
        let is_row = |row: &(Uuid, Post)| row.0 == workspace_id && row.1.id == id;
        if let Some(position) = rows.iter().position(is_row) {
            let (owner, post) = rows.remove(position);
            if !post.words.is_empty() {
                lock(&self.deleted).push((owner, post.created_at));
            }
        }
        Ok(())
    }
}
