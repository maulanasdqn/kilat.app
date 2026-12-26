mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::brand_profile::BrandRepository;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_place::PostPlace;
use kilat_core::domain::post_plan::{PlanTurn, PostPlan};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::post_yes::YesStep;
use kilat_core::domain::yes_news::{YesNews, YesRepository};
use kilat_core::domain::yes_rule::YesRule;
use uuid::Uuid;

async fn create_asked(posts: &SurrealPostRepository, owner: Uuid) -> Post {
    let created = posts.create_post(owner, &PostDraft::default()).await;
    let plan = PostPlan {
        places: vec![PostPlace::Instagram],
        goes_out_at: (Utc::now() - Duration::minutes(5)).trunc_subsecs(3),
        time_zone: "UTC".to_string(),
        ..PostPlan::default()
    };
    let post = Post {
        state: PostState::Ready,
        plan: Some(plan),
        ..created.expect("The database creates a post.")
    };
    save_post(posts, post.build_asked()).await
}

async fn save_post(posts: &SurrealPostRepository, post: Post) -> Post {
    let saved = posts.save_post(&post).await;
    saved.expect("The database saves a post.");
    post
}

async fn list_news(posts: &SurrealPostRepository) -> Vec<YesNews> {
    let found = posts.list_yes_news().await;
    found.expect("The database lists the news.")
}

async fn count_taken(posts: &SurrealPostRepository, turn: PlanTurn, now: DateTime<Utc>) -> usize {
    let span = (now - Duration::hours(3), now);
    let taken = posts.take_due(turn, span).await;
    taken.expect("The database takes the posts.").len()
}

#[tokio::test]
async fn stop_post_before_yes() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let posts = SurrealPostRepository::new(brands.store.clone());
    let (post, now) = (create_asked(&posts, owner).await, Utc::now());
    assert_eq!(count_taken(&posts, PlanTurn::Remind, now).await, 0);
    let found = posts.find_post(owner, post.id).await;
    let found = found.expect("The database reads a post.");
    let found = found.expect("The post is there.");
    assert_eq!(found.find_yes_step(), YesStep::Waits);
    assert_eq!(found.build_yes_key(), post.build_yes_key());
    save_post(&posts, found.build_given(None)).await;
    assert_eq!(count_taken(&posts, PlanTurn::Remind, now).await, 1);
}

#[tokio::test]
async fn take_news_one_time() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let posts = SurrealPostRepository::new(brands.store.clone());
    let post = create_asked(&posts, owner).await;
    let first = list_news(&posts).await;
    assert_eq!(first.len(), 1);
    save_post(&posts, post.clone()).await;
    assert_eq!(list_news(&posts).await[0].yes_step_at, first[0].yes_step_at);
    let take = || posts.take_yes_news(&first[0]);
    assert!(take().await.expect("The database takes the news."));
    assert!(!take().await.expect("The database takes the news."));
    save_post(&posts, post.clone()).await;
    assert!(list_news(&posts).await.is_empty());
    save_post(&posts, post.build_given(None)).await;
    let given = list_news(&posts).await;
    assert_eq!(given[0].owned.post.find_yes_step(), YesStep::Given);
}

#[tokio::test]
async fn save_first_answer() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let posts = SurrealPostRepository::new(brands.store.clone());
    let post = create_asked(&posts, owner).await;
    let wish = post.clone().build_with_wish("Wrong picture", None);
    let wish = wish.expect("The note has words.");
    let given = post.build_given(Some("alex@example.com".to_string()));
    let save = |answer: &Post| {
        let answer = answer.clone();
        let posts = &posts;
        async move { posts.save_answer(&answer, YesStep::Waits).await }
    };
    let (first, second) = tokio::join!(save(&wish), save(&given));
    let first = first.expect("The database saves an answer.");
    let second = second.expect("The database saves an answer.");
    assert_ne!(first, second);
    let found = posts.find_post(owner, wish.id).await;
    let found = found.expect("The database reads a post.");
    let found = found.expect("The post is there.");
    let winner = if first { &wish } else { &given };
    assert_eq!(found.find_yes_step(), winner.find_yes_step());
    assert_eq!(found.find_yes_guest(), winner.find_yes_guest());
}

#[tokio::test]
async fn take_second_ask_later() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let posts = SurrealPostRepository::new(brands.store.clone());
    create_asked(&posts, owner).await;
    let now = Utc::now();
    assert_eq!(count_taken(&posts, PlanTurn::AskAgain, now).await, 0);
    let news = list_news(&posts).await;
    let taken = posts.take_yes_news(&news[0]).await;
    assert!(taken.expect("The database takes the news."));
    assert_eq!(count_taken(&posts, PlanTurn::AskAgain, now).await, 0);
    let query = "UPDATE posts SET yes_mail_at = time::now() - 2h";
    let moved = brands.store.run(query, serde_json::json!({})).await;
    moved.expect("The database moves the time.");
    assert_eq!(count_taken(&posts, PlanTurn::AskAgain, now).await, 1);
    assert_eq!(count_taken(&posts, PlanTurn::AskAgain, now).await, 0);
}

#[tokio::test]
async fn save_rule_of_brand() {
    let Some(brands) = BrandWorld::build().await else {
        return;
    };
    let owner = brands.open_session("one").await.tenant.id;
    let store = kilat_core::adapter::surreal::SurrealBrandRepository::new(brands.store.clone());
    let saved = store.save_yes_rule(owner, YesRule::Guest).await;
    saved.expect("The database saves the rule.");
    let brand = store.find_brand(owner).await;
    let rule = brand.expect("The database reads a brand.").yes_rule;
    assert_eq!(rule, YesRule::Guest);
}
