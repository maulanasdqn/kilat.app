use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{lock, MemoryPostRepository};
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_plan::OwnedPost;
use crate::domain::post_port::PostRepository;
use crate::domain::post_yes::YesStep;
use crate::domain::yes_news::{YesNews, YesRepository};

pub(super) struct NewsRow {
    pub post_id: Uuid,
    pub step: YesStep,
    pub moment: chrono::DateTime<Utc>,
    pub is_taken: bool,
}

impl MemoryPostRepository {
    pub(super) fn update_yes_news(&self, post: &Post) {
        let mut news = lock(&self.yes_news);
        let step = post.find_yes_step();
        let is_row = |row: &NewsRow| row.post_id == post.id;
        if news.iter().any(|row| is_row(row) && row.step == step) {
            return;
        }
        news.retain(|row| !is_row(row));
        if step != YesStep::Free {
            news.push(NewsRow {
                post_id: post.id,
                step,
                moment: Utc::now(),
                is_taken: false,
            });
        }
    }

    pub(super) fn is_ask_sent(&self, post_id: Uuid) -> bool {
        let news = lock(&self.yes_news);
        let mut rows = news.iter();
        rows.any(|row| row.post_id == post_id && row.step == YesStep::Waits && row.is_taken)
    }
}

impl MemoryPostRepository {
    fn has_step(&self, id: Uuid, step: YesStep) -> bool {
        let posts = lock(&self.posts);
        let mut posts = posts.iter();
        posts.any(|(_, post)| post.id == id && post.find_yes_step() == step)
    }
}

#[async_trait]
impl YesRepository for MemoryPostRepository {
    async fn list_yes_news(&self) -> Result<Vec<YesNews>> {
        let posts = lock(&self.posts);
        let news = lock(&self.yes_news);
        let build_row = |row: &NewsRow| {
            let (workspace_id, post) = posts.iter().find(|(_, post)| post.id == row.post_id)?;
            Some(YesNews {
                owned: OwnedPost {
                    workspace_id: *workspace_id,
                    post: post.clone(),
                },
                yes_step_at: row.moment,
            })
        };
        let open = news.iter().filter(|row| !row.is_taken);
        Ok(open.filter_map(build_row).collect())
    }

    async fn take_yes_news(&self, wanted: &YesNews) -> Result<bool> {
        let post = &wanted.owned.post;
        let mut news = lock(&self.yes_news);
        let mut rows = news.iter_mut();
        let row = rows.find(|row| {
            row.post_id == post.id && row.step == post.find_yes_step() && !row.is_taken
        });
        Ok(row.map(|row| row.is_taken = true).is_some())
    }

    async fn save_answer(&self, post: &Post, old: YesStep) -> Result<bool> {
        let is_open = self.has_step(post.id, old);
        if is_open {
            self.save_post(post).await?;
        }
        Ok(is_open)
    }
}
