use async_trait::async_trait;
use chrono::{DateTime, Utc};

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::post_plan::OwnedPost;
use crate::domain::post_stock::StockRepository;

#[async_trait]
impl StockRepository for MemoryPostRepository {
    async fn take_stock_looks(
        &self,
        (before, now): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Vec<OwnedPost>> {
        let mut found = Vec::new();
        for (workspace_id, post) in lock(&self.posts).iter_mut() {
            if !post.is_look_due(before) {
                continue;
            }
            if let Some(stop) = post.stock_stop.as_mut() {
                stop.looked_at = now;
            }
            found.push(OwnedPost {
                workspace_id: *workspace_id,
                post: post.clone(),
            });
        }
        Ok(found)
    }
}
