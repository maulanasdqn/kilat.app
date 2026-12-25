use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_delivery::{find_oldest_send, Delivery, DeliveryRepository};
use crate::domain::post_place::{PostPlace, PostedPlace};
use crate::domain::post_plan::OwnedPost;

impl MemoryPostRepository {
    fn update_post(&self, id: Uuid, update: impl FnOnce(&mut Post)) {
        let mut rows = lock(&self.posts);
        if let Some(row) = rows.iter_mut().find(|(_, row)| row.id == id) {
            update(&mut row.1);
        }
    }
}

#[async_trait]
impl DeliveryRepository for MemoryPostRepository {
    async fn list_sendable(&self, now: DateTime<Utc>) -> Result<Vec<OwnedPost>> {
        let rows = lock(&self.posts);
        let open = rows.iter().filter(|(_, post)| post.is_sending(now));
        let build = |(workspace_id, post): &(Uuid, Post)| OwnedPost {
            workspace_id: *workspace_id,
            post: post.clone(),
        };
        Ok(open.map(build).collect())
    }

    async fn try_take_post(&self, post: &Post, taken: &Delivery) -> Result<bool> {
        let mut is_taken = false;
        self.update_post(post.id, |row| {
            is_taken = row.delivery == post.delivery;
            if is_taken {
                row.delivery = Some(taken.clone());
            }
        });
        Ok(is_taken)
    }

    async fn save_delivery(&self, post_id: Uuid, delivery: &Delivery) -> Result<()> {
        self.update_post(post_id, |row| row.delivery = Some(delivery.clone()));
        Ok(())
    }

    async fn save_sent(&self, post_id: Uuid, posted: &PostedPlace) -> Result<()> {
        self.update_post(post_id, |row| {
            let mut sent = row.clone().build_posted(posted.place, posted.posted_at);
            sent.posted.pop();
            sent.posted.push(posted.clone());
            sent.delivery = Some(Delivery {
                sent: Some(posted.clone()),
                ..Delivery::default()
            });
            *row = sent;
        });
        Ok(())
    }

    async fn open_blog_plans(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()> {
        for (_, post) in lock(&self.posts)
            .iter_mut()
            .filter(|(owner, _)| *owner == workspace_id)
        {
            let has_auto = post.has_auto_place();
            let is_own = post.moved.is_none();
            let Some(plan) = post.plan.as_mut().filter(|_| is_own) else {
                continue;
            };
            let since = if has_auto { find_oldest_send(now) } else { now };
            let place = PostPlace::Wordpress;
            if plan.places.contains(&place) && plan.goes_out_at > since {
                plan.auto_places = vec![place];
                let old = post.delivery.clone().unwrap_or_default();
                post.delivery = Some(old.build_new());
            }
        }
        Ok(())
    }

    async fn close_blog_plans(&self, workspace_id: Uuid) -> Result<()> {
        for (_, post) in lock(&self.posts)
            .iter_mut()
            .filter(|(owner, _)| *owner == workspace_id)
        {
            if let Some(plan) = &mut post.plan {
                plan.auto_places = Vec::new();
                post.delivery = None;
            }
        }
        Ok(())
    }
}
