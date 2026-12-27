use std::cmp::Reverse;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use super::yes_repo::NewsRow;
use crate::domain::port::Result;
use crate::domain::post::{Post, PostState, PostWords};
use crate::domain::post_batch::PostBatch;
use crate::domain::post_list::{PostCounts, PostGroup, PostSearch};
use crate::domain::post_plan::{OwnedPost, PlanTurn};
use crate::domain::post_port::{PostDraft, PostRepository};
use crate::domain::post_result::SavedNumbers;
use crate::domain::post_video::VideoWords;
use crate::domain::result_question::QuestionStop;
use crate::domain::weekly_posts::WeeklyPosts;

#[derive(Default)]
pub struct MemoryPostRepository {
    pub(super) posts: Mutex<Vec<(Uuid, Post)>>,
    pub(super) numbers: Mutex<Vec<(Uuid, SavedNumbers)>>,
    pub(super) stops: Mutex<Vec<(Uuid, QuestionStop)>>,
    pub(super) batches: Mutex<Vec<PostBatch>>,
    pub(super) weekly: Mutex<Vec<WeeklyPosts>>,
    pub(super) yes_news: Mutex<Vec<NewsRow>>,
    pub(super) hidden: Mutex<Vec<(Uuid, String)>>,
    deleted: Mutex<Vec<(Uuid, DateTime<Utc>)>>,
    turns: Mutex<Vec<(Uuid, PlanTurn, DateTime<Utc>)>>,
    phoned: Mutex<Vec<(Uuid, DateTime<Utc>)>>,
}

#[async_trait]
impl PostRepository for MemoryPostRepository {
    async fn create_post(&self, workspace_id: Uuid, draft: &PostDraft) -> Result<Post> {
        let post = Post {
            id: Uuid::new_v4(),
            ad_id: draft.ad_id,
            idea: draft.idea.clone(),
            theme: draft.theme.clone(),
            question_id: draft.question_id,
            like_id: draft.like_id,
            opening: draft.opening,
            angle: draft.angle,
            product: draft.product.clone(),
            language: draft.language.clone(),
            state: PostState::Writing,
            problem: None,
            words: PostWords::default(),
            place_words: Vec::new(),
            claims: Vec::new(),
            kept_words: Vec::new(),
            before: None,
            proofs: Vec::new(),
            change_count: 0,
            started_at: Utc::now(),
            used_at: None,
            plan: None,
            delivery: None,
            posted: Vec::new(),
            video: VideoWords::default(),
            moved: None,
            copy_of: draft.copy_of,
            carousel: None,
            article: draft.article.clone(),
            created_at: Utc::now(),
        };
        lock(&self.posts).push((workspace_id, post.clone()));
        Ok(post)
    }

    async fn find_post(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Post>> {
        let rows = self.list_posts(workspace_id).await?;
        Ok(rows.into_iter().find(|post| post.id == id))
    }

    async fn find_copy(&self, workspace_id: Uuid, copy: (Uuid, bool)) -> Result<Option<Post>> {
        let rows = self.list_posts(workspace_id).await?;
        let find = |post: &Post| (post.copy_of, post.article.is_some()) == (Some(copy.0), copy.1);
        Ok(rows.into_iter().rfind(find))
    }

    async fn list_posts(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let rows = lock(&self.posts);
        let owned = rows.iter().filter(|(owner, _)| *owner == workspace_id);
        let mut posts: Vec<Post> = owned.map(|(_, post)| post.clone()).collect();
        posts.sort_by_key(|post| Reverse(post.created_at));
        Ok(posts)
    }

    async fn list_group(
        &self,
        workspace_id: Uuid,
        (group, search): (PostGroup, &PostSearch),
        max: usize,
    ) -> Result<Vec<Post>> {
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| search.is_match(post));
        posts.retain(|post| group == PostGroup::All || post.find_group() == group);
        match group {
            PostGroup::All => {}
            PostGroup::Ready => posts.sort_by_key(Post::get_task_order),
            PostGroup::Planned => {
                posts.sort_by_key(|post| post.plan.as_ref().map(|plan| plan.goes_out_at));
            }
            PostGroup::WentOut => {
                posts.sort_by_key(|post| Reverse(post.find_went_out().map(|last| last.at)));
            }
        }
        posts.truncate(max);
        Ok(posts)
    }

    async fn count_groups(&self, workspace_id: Uuid, search: &PostSearch) -> Result<PostCounts> {
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| search.is_match(post));
        let count = |group| {
            let posts = posts.iter();
            posts.filter(|post| post.find_group() == group).count()
        };
        let failed = posts.iter().filter(|post| post.is_failed_draft()).count();
        Ok(PostCounts {
            ready: count(PostGroup::Ready) - failed,
            failed,
            planned: count(PostGroup::Planned),
            went_out: count(PostGroup::WentOut),
        })
    }

    async fn count_posts(&self, workspace_id: Uuid, since: DateTime<Utc>) -> Result<i64> {
        let now = Utc::now();
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| {
            if post.copy_of.is_some() {
                return false;
            }
            let is_running = post.state == PostState::Writing && !post.is_late(now);
            post.created_at >= since && (is_running || !post.words.is_empty())
        });
        let deleted = lock(&self.deleted);
        let is_counted = |row: &&(Uuid, DateTime<Utc>)| row.0 == workspace_id && row.1 >= since;
        let count = posts.len() + deleted.iter().filter(is_counted).count();
        Ok(i64::try_from(count).unwrap_or(i64::MAX))
    }

    async fn save_post(&self, post: &Post) -> Result<()> {
        self.update_yes_news(post);
        let mut rows = lock(&self.posts);
        if let Some(row) = rows.iter_mut().find(|(_, row)| row.id == post.id) {
            let delivery = row.1.delivery.take();
            row.1 = Post {
                delivery,
                ..post.clone()
            };
        }
        Ok(())
    }

    async fn list_planned(&self, workspace_id: Uuid) -> Result<Vec<Post>> {
        let mut posts = self.list_posts(workspace_id).await?;
        posts.retain(|post| post.plan.is_some() || !post.posted.is_empty());
        Ok(posts)
    }

    async fn take_due(
        &self,
        turn: PlanTurn,
        (since, until): (DateTime<Utc>, DateTime<Utc>),
    ) -> Result<Vec<OwnedPost>> {
        let mut turns = lock(&self.turns);
        let mut found = Vec::new();
        for (workspace_id, post) in lock(&self.posts).iter() {
            let Some(due_at) = post.plan.as_ref().map(|plan| plan.goes_out_at) else {
                continue;
            };
            let key = (post.id, turn, due_at);
            let is_phoned = || lock(&self.phoned).contains(&(post.id, due_at));
            if turn == PlanTurn::Mail && !is_phoned() {
                continue;
            }
            let is_open = match turn {
                PlanTurn::ReadPrice => true,
                PlanTurn::AskAgain => self.is_ask_sent(post.id),
                PlanTurn::Remind | PlanTurn::Mail => !post.is_held(),
            };
            if is_open && due_at > since && due_at <= until && !turns.contains(&key) {
                turns.push(key);
                found.push(OwnedPost {
                    workspace_id: *workspace_id,
                    post: post.clone(),
                });
            }
        }
        Ok(found)
    }

    async fn save_phoned(&self, post_id: Uuid, due_at: DateTime<Utc>) -> Result<()> {
        lock(&self.phoned).push((post_id, due_at));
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
