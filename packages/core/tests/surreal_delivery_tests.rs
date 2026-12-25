use chrono::{DateTime, Duration, SubsecRound, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::blog::BlogProblem;
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_delivery::{Delivery, DeliveryRepository};
use kilat_core::domain::post_place::{PostPlace, PostedPlace};
use kilat_core::domain::post_plan::PostPlan;
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

async fn create_planned(
    posts: &SurrealPostRepository,
    (workspace_id, places): (Uuid, Vec<PostPlace>),
    goes_out_at: DateTime<Utc>,
) -> Post {
    let created = posts.create_post(workspace_id, &PostDraft::default()).await;
    let post = Post {
        state: PostState::Ready,
        plan: Some(PostPlan {
            places,
            auto_places: vec![PostPlace::Wordpress],
            goes_out_at,
            time_zone: "UTC".to_string(),
            ..PostPlan::default()
        }),
        ..created.expect("The database creates a post.")
    };
    let saved = posts.save_post(&post).await;
    saved.expect("The database saves the post.");
    post
}

async fn load_post(posts: &SurrealPostRepository, workspace_id: Uuid, id: Uuid) -> Post {
    let found = posts.find_post(workspace_id, id).await;
    let found = found.expect("The database reads the post.");
    found.expect("The post exists.")
}

#[tokio::test]
async fn take_post_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let (workspace_id, now) = (Uuid::new_v4(), Utc::now());
    let places = vec![PostPlace::Instagram, PostPlace::Wordpress];
    let minute = Duration::minutes(1);
    let due = create_planned(&posts, (workspace_id, places.clone()), now - minute).await;
    create_planned(&posts, (workspace_id, places), now + minute).await;
    let rows = posts
        .list_sendable(now)
        .await
        .expect("The database reads it.");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].workspace_id, rows[0].post.id),
        (workspace_id, due.id)
    );
    let taken = Delivery::default().build_taken(now.trunc_subsecs(3));
    let (first, second) = tokio::join!(
        posts.try_take_post(&due, &taken),
        posts.try_take_post(&due, &taken)
    );
    let both = [
        first.expect("The database runs it."),
        second.expect("The database runs it."),
    ];
    assert_eq!(both.iter().filter(|is_taken| **is_taken).count(), 1);
    posts.save_post(&due).await.expect("The database saves it.");
    let found = load_post(&posts, workspace_id, due.id).await;
    assert_eq!(found.delivery, Some(taken));
}

#[tokio::test]
async fn save_sent_place() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let (workspace_id, now) = (Uuid::new_v4(), Utc::now().trunc_subsecs(3));
    let sent = PostedPlace {
        is_auto: true,
        link: Some("https://northbeam.example/?p=1".to_string()),
        ..PostedPlace::new(PostPlace::Wordpress, now)
    };
    let places = vec![PostPlace::Instagram, PostPlace::Wordpress];
    let both = create_planned(&posts, (workspace_id, places), now).await;
    posts
        .save_sent(both.id, &sent)
        .await
        .expect("The database saves it.");
    let found = load_post(&posts, workspace_id, both.id).await;
    assert_eq!(found.list_hand_places(), [PostPlace::Instagram]);
    assert_eq!(found.posted, std::slice::from_ref(&sent));
    assert!(!found.has_auto_place());
    let only = vec![PostPlace::Wordpress];
    let single = create_planned(&posts, (workspace_id, only), now).await;
    posts
        .save_sent(single.id, &sent)
        .await
        .expect("The database saves it.");
    let found = load_post(&posts, workspace_id, single.id).await;
    assert_eq!((found.plan, found.used_at), (None, Some(now)));
    let rows = posts
        .list_planned(workspace_id)
        .await
        .expect("The database reads it.");
    assert_eq!(rows.len(), 2);
}

#[tokio::test]
async fn open_and_close_plans() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let (workspace_id, now) = (Uuid::new_v4(), Utc::now());
    let places = vec![PostPlace::Wordpress];
    let hour = Duration::hours(1);
    let next = create_planned(&posts, (workspace_id, places.clone()), now + hour).await;
    let late = create_planned(&posts, (workspace_id, places), now - hour).await;
    let stopped = Delivery {
        draft_id: Some(4),
        problem: Some(BlogProblem::Login),
        ..Delivery::default()
    };
    let saved = posts.save_delivery(late.id, &stopped).await;
    saved.expect("The database saves it.");
    assert!(posts
        .list_sendable(now)
        .await
        .expect("The database reads it.")
        .is_empty());
    let opened = posts.open_blog_plans(workspace_id, now).await;
    opened.expect("The database opens the plans.");
    let found = load_post(&posts, workspace_id, late.id).await;
    assert_eq!(found.delivery, Some(stopped.build_new()));
    let closed = posts.close_blog_plans(workspace_id).await;
    closed.expect("The database closes the plans.");
    let opened = posts.open_blog_plans(workspace_id, now).await;
    opened.expect("The database opens the plans.");
    let found = load_post(&posts, workspace_id, late.id).await;
    assert!(!found.has_auto_place());
    let found = load_post(&posts, workspace_id, next.id).await;
    assert!(found.has_auto_place());
}
