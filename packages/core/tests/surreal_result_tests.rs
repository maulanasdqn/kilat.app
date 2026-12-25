use chrono::Utc;
use kilat_core::adapter::memory::MemoryPostRepository;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post::{Post, PostDraft};
use kilat_core::domain::post_place::{PostPlace, PostedPlace};
use kilat_core::domain::post_port::PostRepository;
use kilat_core::domain::post_result::{list_results, ResultNumbers, SavedNumbers};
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

async fn create_out(posts: &dyn PostRepository, owner: Uuid) -> Post {
    let draft = PostDraft::default();
    let post = posts.create_post(owner, &draft).await;
    let mut post = post.expect("The post was not saved.");
    for place in [PostPlace::Instagram, PostPlace::Tiktok] {
        post.posted.push(PostedPlace::new(place, Utc::now()));
    }
    let saved = posts.save_post(&post).await;
    saved.expect("The post did not change.");
    post
}

async fn save_views(posts: &dyn PostRepository, (owner, post): (Uuid, &Post), views: i64) {
    let saved = SavedNumbers {
        post_id: post.id,
        turn: post.posted[1].build_turn(),
        numbers: ResultNumbers {
            views,
            shares: Some(3),
            ..ResultNumbers::default()
        },
        saved_at: Utc::now(),
    };
    let answer = posts.save_numbers(owner, &saved).await;
    answer.expect("The numbers were not saved.");
}

async fn list_views(posts: &dyn PostRepository, owner: Uuid) -> Vec<Option<ResultNumbers>> {
    let rows = posts.list_posted(owner).await;
    let numbers = posts.list_numbers(owner).await;
    let (rows, numbers) = (
        rows.expect("The posts did not load."),
        numbers.expect("The numbers did not load."),
    );
    let results = list_results(rows, &numbers);
    let views = results
        .into_iter()
        .map(|row| row.saved.map(|saved| saved.numbers));
    views.collect()
}

async fn test_numbers(posts: &dyn PostRepository) {
    let (owner, other) = (Uuid::new_v4(), Uuid::new_v4());
    let post = create_out(posts, owner).await;
    let draft = posts.create_post(owner, &PostDraft::default()).await;
    draft.expect("The post was not saved.");
    create_out(posts, other).await;
    assert_eq!(list_views(posts, owner).await, [None, None]);
    for views in [20, 2_300] {
        save_views(posts, (owner, &post), views).await;
    }
    let numbers = ResultNumbers {
        views: 2_300,
        shares: Some(3),
        ..ResultNumbers::default()
    };
    assert_eq!(list_views(posts, owner).await, [Some(numbers), None]);
    assert_eq!(list_views(posts, other).await, [None, None]);
    let deleted = posts.delete_post(owner, post.id).await;
    deleted.expect("The post was not deleted.");
    assert!(list_views(posts, owner).await.is_empty());
}

#[tokio::test]
async fn save_numbers_in_memory() {
    test_numbers(&MemoryPostRepository::default()).await;
}

#[tokio::test]
async fn save_numbers_in_surreal() {
    let Some(store) = connect_store().await else {
        return;
    };
    test_numbers(&SurrealPostRepository::new(store)).await;
}
