use std::sync::Arc;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::domain::blog::{
    BlogAccess, BlogAnswer, BlogHome, BlogLink, BlogLogin, BlogProblem, BlogRepository, BlogSite,
};
use crate::domain::blog_article::build_article;
use crate::domain::media_port::MediaStore;
use crate::domain::port::Result;
use crate::domain::post::Post;
use crate::domain::post_delivery::{Delivery, DeliveryRepository};
use crate::domain::post_place::{PostPlace, PostedPlace};
use crate::domain::post_plan::{OwnedPost, PostPlan};
use crate::infrastructure::secret_box::SecretBox;

pub struct BlogParts {
    pub links: Arc<dyn BlogRepository>,
    pub posts: Arc<dyn DeliveryRepository>,
    pub media: Arc<dyn MediaStore>,
    pub site: Arc<dyn BlogSite>,
    pub vault: SecretBox,
}

pub struct BlogService {
    pub parts: BlogParts,
}

pub struct NewLogin {
    pub workspace_id: Uuid,
    pub person_id: Option<Uuid>,
    pub home: BlogHome,
    pub login: BlogLogin,
}

impl BlogService {
    pub fn new(parts: BlogParts) -> Self {
        Self { parts }
    }

    pub async fn save_login(&self, new: NewLogin, now: DateTime<Utc>) -> Result<BlogAnswer<()>> {
        let access = BlogAccess {
            home: &new.home,
            login: &new.login,
        };
        if let Err(problem) = self.parts.site.validate_login(access).await {
            return Ok(Err(problem));
        }
        let owner = new.workspace_id.to_string();
        let link = BlogLink {
            workspace_id: new.workspace_id,
            secret: self.parts.vault.close(&new.login.password, &owner)?,
            home: new.home,
            user: new.login.user,
            linked_by: new.person_id,
            linked_at: now,
            is_lost: false,
        };
        self.parts.links.save_link(&link).await?;
        self.parts
            .posts
            .open_blog_plans(new.workspace_id, now)
            .await?;
        Ok(Ok(()))
    }

    pub async fn delete_login(&self, workspace_id: Uuid) -> Result<()> {
        self.parts.posts.close_blog_plans(workspace_id).await?;
        self.parts.links.delete_link(workspace_id).await
    }

    fn open_login(&self, link: &BlogLink) -> Result<BlogLogin> {
        let owner = link.workspace_id.to_string();
        Ok(BlogLogin {
            user: link.user.clone(),
            password: self.parts.vault.open(&link.secret, &owner)?,
        })
    }

    async fn save_draft(
        &self,
        access: BlogAccess<'_>,
        (post, delivery): (&Post, &mut Delivery),
    ) -> Result<BlogAnswer<i64>> {
        if let Some(id) = delivery.draft_id {
            return Ok(Ok(id));
        }
        let picture = match &post.product.image_key {
            Some(key) => self.parts.media.find_object(key).await?,
            None => None,
        };
        let article = build_article(post, picture);
        let saved = self.parts.site.save_draft(access, &article).await;
        if let Ok(id) = saved {
            delivery.draft_id = Some(id);
            self.parts.posts.save_delivery(post.id, delivery).await?;
        }
        Ok(saved)
    }

    async fn send_article(
        &self,
        link: &BlogLink,
        (post, delivery): (&Post, &mut Delivery),
    ) -> Result<BlogAnswer<String>> {
        let login = self.open_login(link)?;
        let access = BlogAccess {
            home: &link.home,
            login: &login,
        };
        let id = match self.save_draft(access, (post, delivery)).await? {
            Ok(id) => id,
            Err(problem) => return Ok(Err(problem)),
        };
        let article = build_article(post, None);
        Ok(self.parts.site.publish_draft(access, (id, &article)).await)
    }

    async fn send_with_link(
        &self,
        owned: &OwnedPost,
        delivery: &mut Delivery,
    ) -> Result<BlogAnswer<String>> {
        if owned.post.is_too_late(Utc::now()) {
            return Ok(Err(BlogProblem::Late));
        }
        let link = self.parts.links.find_link(owned.workspace_id).await?;
        let Some(link) = link.filter(|link| !link.is_lost) else {
            return Ok(Err(BlogProblem::Login));
        };
        let answer = self.send_article(&link, (&owned.post, delivery)).await?;
        if answer == Err(BlogProblem::Login) {
            self.parts.links.set_link_lost(&link).await?;
        }
        Ok(answer)
    }

    async fn save_answer(
        &self,
        (post, taken): (&Post, &Delivery),
        answer: BlogAnswer<String>,
    ) -> Result<Option<Post>> {
        let posts = &self.parts.posts;
        let problem = match answer {
            Err(problem) => problem,
            Ok(link) => {
                let posted = PostedPlace {
                    is_auto: true,
                    link: Some(link),
                    from_plan: post.plan.as_ref().map(PostPlan::build_old),
                    ..PostedPlace::new(PostPlace::Wordpress, Utc::now())
                };
                posts.save_sent(post.id, &posted).await?;
                return Ok(None);
            }
        };
        let failed = taken.build_failed(problem, Utc::now());
        posts.save_delivery(post.id, &failed).await?;
        let is_over = failed.problem.is_some();
        Ok(is_over.then(|| Post {
            delivery: Some(failed),
            ..post.clone()
        }))
    }

    async fn send_post(&self, owned: &OwnedPost, now: DateTime<Utc>) -> Result<Option<Post>> {
        let post = &owned.post;
        let old = post.delivery.clone().unwrap_or_default();
        if let Some(sent) = &old.sent {
            self.parts.posts.save_sent(post.id, sent).await?;
            return Ok(None);
        }
        let mut taken = old.build_taken(now);
        if !self.parts.posts.try_take_post(post, &taken).await? {
            return Ok(None);
        }
        let answer = self.send_with_link(owned, &mut taken).await;
        let answer = answer.unwrap_or_else(|error| {
            tracing::error!(id = %post.id, %error, "A post did not start its way to the blog.");
            Err(BlogProblem::Silent)
        });
        self.save_answer((post, &taken), answer).await
    }

    pub async fn send_due_posts(&self, now: DateTime<Utc>) -> Result<Vec<OwnedPost>> {
        let mut stopped = Vec::new();
        for owned in self.parts.posts.list_sendable(now).await? {
            if !owned.post.can_send(now) {
                continue;
            }
            match self.send_post(&owned, now).await {
                Ok(Some(post)) => stopped.push(OwnedPost { post, ..owned }),
                Ok(None) => {}
                Err(error) => {
                    tracing::error!(id = %owned.post.id, %error, "The state of a sent post was not saved.");
                }
            }
        }
        Ok(stopped)
    }
}

#[cfg(test)]
#[path = "blog_service_tests.rs"]
mod tests;
