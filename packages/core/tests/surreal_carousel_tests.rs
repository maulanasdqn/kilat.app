use chrono::Utc;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::article::ArticleWork;
use kilat_core::domain::card_color::list_card_colors;
use kilat_core::domain::carousel::{CardWords, Carousel};
use kilat_core::domain::post::{Post, PostProduct};
use kilat_core::domain::post_place::{PostPlace, PostedPlace};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::post_result::ResultRepository;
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

fn build_carousel() -> Carousel {
    let colors = list_card_colors(&["#0D3B32".to_string()]);
    let started = Carousel::start(None, ("Glow", colors), Utc::now());
    let words = ["One", "Two"].map(|large| CardWords {
        large: large.to_string(),
        small: "Small".to_string(),
    });
    started.build_written(words.to_vec())
}

#[tokio::test]
async fn save_and_load_carousel() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let draft = PostDraft {
        ad_id: None,
        idea: None,
        theme: Some("Show how to use it".to_string()),
        question_id: None,
        like_id: None,
        opening: None,
        angle: None,
        product: PostProduct::default(),
        language: "English".to_string(),
        copy_of: None,
        article: None,
    };
    let post = posts.create_post(owner, &draft).await.unwrap();
    assert_eq!((&post.carousel, &post.theme), (&None, &draft.theme));
    let carousel = build_carousel();
    let changed = Post {
        carousel: Some(carousel.clone()),
        ..post
    };
    posts.save_post(&changed).await.unwrap();
    let found = posts.find_post(owner, changed.id).await.unwrap().unwrap();
    assert_eq!(found.carousel, Some(carousel));
    let place = PostedPlace::new(PostPlace::Instagram, Utc::now());
    let posted = Post {
        posted: vec![place],
        ..found
    };
    posts.save_post(&posted).await.unwrap();
    let rows = posts.list_posted(owner).await.unwrap();
    assert!(rows[0].is_carousel(), "{:?}", rows[0].carousel);
}

#[tokio::test]
async fn find_copy_of_post() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let source = posts
        .create_post(owner, &PostDraft::default())
        .await
        .unwrap();
    assert_eq!(
        posts.find_copy(owner, (source.id, false)).await.unwrap(),
        None
    );
    let draft = PostDraft::build_copy(&source);
    let copy = posts.create_post(owner, &draft).await.unwrap();
    let found = posts
        .find_copy(owner, (source.id, false))
        .await
        .unwrap()
        .unwrap();
    assert_eq!((found.id, found.copy_of), (copy.id, Some(source.id)));
    let other = posts
        .find_copy(Uuid::new_v4(), (source.id, false))
        .await
        .unwrap();
    assert_eq!(other, None);
    let since = chrono::Utc::now() - chrono::Duration::hours(1);
    assert_eq!(posts.count_posts(owner, since).await.unwrap(), 1);
    posts.delete_post(owner, copy.id).await.unwrap();
    assert_eq!(
        posts.find_copy(owner, (source.id, false)).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn find_article_of_post() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let draft = PostDraft::default();
    let source = posts.create_post(owner, &draft).await.unwrap();
    let cards = PostDraft::build_copy(&source);
    posts.create_post(owner, &cards).await.unwrap();
    let is_article = (source.id, true);
    assert_eq!(posts.find_copy(owner, is_article).await.unwrap(), None);
    let mut article = PostDraft::build_article(&source);
    article.article = Some(ArticleWork {
        headings: vec!["Why it helps".to_string()],
        known_text: "Fresh".to_string(),
    });
    let created = posts.create_post(owner, &article).await.unwrap();
    posts.save_post(&created).await.unwrap();
    let found = posts.find_copy(owner, is_article).await.unwrap().unwrap();
    assert_eq!((found.id, found.article), (created.id, article.article));
}
