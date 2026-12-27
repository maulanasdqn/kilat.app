mod brand_world;

use brand_world::BrandWorld;
use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::SurrealPostRepository;
use kilat_core::domain::post::{Post, PostProduct, PostState, PostWords};
use kilat_core::domain::post_list::{PostGroup, PostSearch};
use kilat_core::domain::post_plan::{PlanTurn, PostPlace, PostPlan};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::post_stock::{StockRepository, StockStep, StockStop};
use uuid::Uuid;

async fn save_stop(
    posts: &SurrealPostRepository,
    (owner, step): (Uuid, Option<StockStep>),
    looked_at: DateTime<Utc>,
) -> Post {
    let draft = PostDraft {
        product: PostProduct {
            title: "House Blend".to_string(),
            ..PostProduct::default()
        },
        ..PostDraft::default()
    };
    let post = posts.create_post(owner, &draft).await;
    let has_plan = step == Some(StockStep::Open);
    let post = Post {
        state: PostState::Ready,
        words: PostWords {
            first_line: format!("{step:?}"),
            ..PostWords::default()
        },
        plan: has_plan.then(|| PostPlan {
            places: vec![PostPlace::Instagram],
            goes_out_at: Utc::now() + Duration::minutes(20),
            time_zone: "Europe/Berlin".to_string(),
            ..PostPlan::default()
        }),
        stock_stop: step.map(|step| StockStop {
            step,
            looked_at,
            person_id: Some(owner),
        }),
        ..post.expect("The post did not save.")
    };
    let saved = posts.save_post(&post).await;
    saved.expect("The stop did not save.");
    post
}

async fn list_looks(posts: &SurrealPostRepository, now: DateTime<Utc>) -> Vec<Uuid> {
    let rows = posts.take_stock_looks((now - Duration::days(1), now)).await;
    let rows = rows.expect("The looks did not load.").into_iter();
    let mut ids: Vec<Uuid> = rows.map(|row| row.post.id).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn take_stock_looks_once() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let posts = SurrealPostRepository::new(world.store.clone());
    let (owner, now) = (Uuid::new_v4(), Utc::now());
    let old = now - Duration::hours(25);
    let mut wanted = Vec::new();
    for step in [StockStep::Open, StockStep::Wait] {
        let post = save_stop(&posts, (owner, Some(step)), old).await;
        wanted.push(post.id);
    }
    for step in [None, Some(StockStep::Anyway), Some(StockStep::Back)] {
        save_stop(&posts, (owner, step), old).await;
    }
    save_stop(&posts, (owner, Some(StockStep::Wait)), now).await;
    wanted.sort();
    assert_eq!(list_looks(&posts, now).await, wanted);
    assert!(list_looks(&posts, now).await.is_empty());
}

#[tokio::test]
async fn load_stop_of_post() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let posts = SurrealPostRepository::new(world.store.clone());
    let (owner, now) = (Uuid::new_v4(), Utc::now());
    let back = save_stop(&posts, (owner, Some(StockStep::Back)), now).await;
    save_stop(&posts, (owner, None), now).await;
    let found = posts.find_post(owner, back.id).await;
    let found = found.expect("The post did not load.");
    assert_eq!(found.and_then(|post| post.stock_stop), back.stock_stop);
    let search = PostSearch::parse("");
    let ready = posts
        .list_group(owner, (PostGroup::Ready, &search), 5)
        .await;
    let ready = ready.expect("The list did not load.");
    assert_eq!((ready.len(), ready[0].id), (2, back.id));
    save_stop(&posts, (owner, Some(StockStep::Open)), now).await;
    let limits = (now, now + Duration::minutes(30));
    for count in [1, 0] {
        let due = posts.take_due(PlanTurn::ReadStock, limits).await;
        assert_eq!(due.expect("The posts did not load.").len(), count);
    }
}
