use super::*;
use crate::adapter::memory::{
    FakeBlog, MemoryBlogRepository, MemoryMediaStore, MemoryPostRepository,
};
use crate::domain::post::PostState;
use crate::domain::post_plan::PostPlan;
use crate::domain::post_port::PostDraft;
use crate::domain::post_port::PostRepository;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use chrono::Duration;

struct World {
    service: BlogService,
    site: Arc<FakeBlog>,
    posts: Arc<MemoryPostRepository>,
    workspace_id: Uuid,
}

impl World {
    async fn build() -> Self {
        let site = Arc::new(FakeBlog::default());
        let posts = Arc::new(MemoryPostRepository::default());
        let vault = SecretBox::new(&STANDARD.encode([7; 32])).expect("The key is correct.");
        let service = BlogService::new(BlogParts {
            links: Arc::new(MemoryBlogRepository::default()),
            posts: posts.clone(),
            media: Arc::new(MemoryMediaStore::default()),
            site: site.clone(),
            vault,
        });
        let world = Self {
            service,
            site,
            posts,
            workspace_id: Uuid::new_v4(),
        };
        assert_eq!(world.log_in("abcd").await, Ok(()));
        world
    }

    async fn log_in(&self, password: &str) -> BlogAnswer<()> {
        let home = self.site.find_home("northbeam.example").await;
        let new = NewLogin {
            workspace_id: self.workspace_id,
            person_id: None,
            home: home?,
            login: BlogLogin {
                user: "sam".to_string(),
                password: password.to_string(),
            },
        };
        let saved = self.service.save_login(new, Utc::now()).await;
        saved.expect("The memory saves the login.")
    }

    async fn create_due(&self, minutes: i64) -> Post {
        let draft = PostDraft::default();
        let post = self.posts.create_post(self.workspace_id, &draft).await;
        let post = Post {
            state: PostState::Ready,
            plan: Some(PostPlan {
                places: vec![PostPlace::Wordpress],
                auto_places: vec![PostPlace::Wordpress],
                goes_out_at: Utc::now() - Duration::minutes(minutes),
                ..PostPlan::default()
            }),
            ..post.expect("The memory creates a post.")
        };
        let saved = self.posts.save_post(&post).await;
        saved.expect("The memory saves the post.");
        post
    }

    async fn send(&self, minutes: i64) -> Vec<OwnedPost> {
        let now = Utc::now() + Duration::minutes(minutes);
        let sent = self.service.send_due_posts(now).await;
        sent.expect("The turn runs.")
    }

    async fn find(&self, id: Uuid) -> Post {
        let found = self.posts.find_post(self.workspace_id, id).await;
        let found = found.expect("The memory reads the post.");
        found.expect("The post exists.")
    }
}

#[tokio::test]
async fn send_post_once() {
    let world = World::build().await;
    let post = world.create_due(1).await;
    for minutes in [0, 10] {
        assert!(world.send(minutes).await.is_empty());
    }
    assert_eq!(world.site.list_published().len(), 1);
    let sent = world.find(post.id).await;
    assert_eq!(sent.plan, None);
    assert!(sent.used_at.is_some());
    let posted = &sent.posted[0];
    assert!(posted.is_auto && posted.place == PostPlace::Wordpress);
    let link = posted.link.as_deref();
    assert_eq!(link, Some("https://northbeam.example/?p=1"));
}

#[tokio::test]
async fn use_one_draft() {
    let world = World::build().await;
    let post = world.create_due(1).await;
    world.site.set_problem(Some(BlogProblem::Silent));
    assert!(world.send(0).await.is_empty());
    assert!(world.send(1).await.is_empty());
    let waiting = world.find(post.id).await.delivery;
    let waiting = waiting.expect("The post waits.");
    assert_eq!((waiting.tries, waiting.draft_id), (1, Some(1)));
    world.site.set_problem(None);
    world.send(6).await;
    assert_eq!(world.site.list_published().len(), 1);
    assert!(world.find(post.id).await.plan.is_none());
}

#[tokio::test]
async fn stop_after_lost_login() {
    let world = World::build().await;
    let post = world.create_due(1).await;
    world.site.set_problem(Some(BlogProblem::Login));
    let stopped = world.send(0).await;
    assert_eq!(stopped.len(), 1);
    assert_eq!(
        stopped[0].post.find_send_problem(),
        Some(BlogProblem::Login)
    );
    let links = &world.service.parts.links;
    let link = links.find_link(world.workspace_id).await;
    let link = link.expect("The memory reads the login.");
    assert!(link.is_some_and(|link| link.is_lost && !link.secret.contains("abcd")));
    assert!(world.send(10).await.is_empty());
    world.site.set_problem(None);
    assert_eq!(world.log_in("wrong").await, Err(BlogProblem::Login));
    assert_eq!(world.log_in("efgh").await, Ok(()));
    world.send(10).await;
    assert!(world.find(post.id).await.plan.is_none());
}

#[tokio::test]
async fn send_after_block() {
    let world = World::build().await;
    let blocked = world.create_due(2).await;
    world.site.set_problem(Some(BlogProblem::Blocked));
    assert_eq!(world.send(0).await.len(), 1);
    let found = world.find(blocked.id).await;
    assert_eq!(found.find_send_problem(), Some(BlogProblem::Blocked));
    world.site.set_problem(None);
    let other = world.create_due(1).await;
    assert!(world.send(0).await.is_empty());
    assert!(world.find(other.id).await.plan.is_none());
}

#[tokio::test]
async fn hold_late_posts() {
    let world = World::build().await;
    let post = world.create_due(25 * 60).await;
    assert_eq!(world.send(0).await.len(), 1);
    let found = world.find(post.id).await;
    assert_eq!(found.find_send_problem(), Some(BlogProblem::Late));
    assert!(world.site.list_published().is_empty());
}

#[tokio::test]
async fn post_by_hand_later() {
    let world = World::build().await;
    let post = world.create_due(-60).await;
    let deleted = world.service.delete_login(world.workspace_id).await;
    deleted.expect("The memory deletes the login.");
    let found = world.find(post.id).await;
    assert_eq!(found.list_hand_places(), [PostPlace::Wordpress]);
    assert_eq!(world.log_in("abcd").await, Ok(()));
    assert!(world.find(post.id).await.has_auto_place());
}
