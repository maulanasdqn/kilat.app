use chrono::Utc;
use kilat_core::adapter::memory::MemoryPostRepository;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_place::{PostPlace, PostedPlace};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::post_result::{
    list_results, ResultNumbers, ResultRepository, SavedNumbers,
};
use kilat_core::domain::result_question::QuestionStop;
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

async fn list_turns(posts: &dyn PostRepository, owner: Uuid) -> Vec<String> {
    let stops = posts.list_stops(owner).await;
    let stops = stops.expect("The stops did not load.");
    stops.into_iter().map(|stop| stop.turn).collect()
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
    let stop = QuestionStop {
        post_id: post.id,
        turn: post.posted[0].build_turn(),
        stopped_at: Utc::now(),
    };
    for _ in 0..2 {
        let saved = posts.save_stop(owner, &stop).await;
        saved.expect("The stop was not saved.");
    }
    assert_eq!(list_turns(posts, owner).await, [stop.turn]);
    assert!(list_turns(posts, other).await.is_empty());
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

#[tokio::test]
async fn list_posted_article() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let post = create_out(&posts, owner).await;
    let copy = PostDraft::build_article(&post);
    let article = posts.create_post(owner, &copy).await;
    let mut article = article.expect("The article was not saved.");
    let place = PostedPlace::new(PostPlace::Wordpress, Utc::now());
    article.posted.push(place);
    let saved = posts.save_post(&article).await;
    saved.expect("The article did not change.");
    let rows = posts.list_posted(owner).await;
    let rows = rows.expect("The posts did not load.");
    let has_article: Vec<bool> = rows.iter().map(|row| row.article.is_some()).collect();
    assert_eq!(has_article, [true, false]);
}
