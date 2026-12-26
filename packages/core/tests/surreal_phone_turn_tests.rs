mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{PlanTurn, PostPlan};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use uuid::Uuid;

async fn create_planned(posts: &SurrealPostRepository, owner: Uuid) -> Post {
    let created = posts.create_post(owner, &PostDraft::default()).await;
    let plan = PostPlan {
        places: vec![PostPlace::Instagram],
        goes_out_at: (Utc::now() - Duration::minutes(11)).trunc_subsecs(3),
        time_zone: "UTC".to_string(),
        ..PostPlan::default()
    };
    let post = Post {
        state: PostState::Ready,
        plan: Some(plan),
        ..created.expect("The database creates a post.")
    };
    let saved = posts.save_post(&post).await;
    saved.expect("The database saves a post.");
    post
}

async fn count_mails(posts: &SurrealPostRepository, now: DateTime<Utc>) -> usize {
    let span = (now - Duration::hours(3), now - Duration::minutes(10));
    let taken = posts.take_due(PlanTurn::Mail, span).await;
    taken.expect("The database takes the posts.").len()
}

#[tokio::test]
async fn take_mail_after_phone() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let posts = SurrealPostRepository::new(brands.store.clone());
    let (post, now) = (create_planned(&posts, owner).await, Utc::now());
    let due_at = post.plan.as_ref().map_or(now, |plan| plan.goes_out_at);
    assert_eq!(count_mails(&posts, now).await, 0);
    let saved = posts
        .save_phoned(post.id, due_at - Duration::hours(1))
        .await;
    saved.expect("The database saves the reminder.");
    assert_eq!(count_mails(&posts, now).await, 0);
    let saved = posts.save_phoned(post.id, due_at).await;
    saved.expect("The database saves the reminder.");
    assert_eq!(count_mails(&posts, now).await, 1);
    assert_eq!(count_mails(&posts, now).await, 0);
}
