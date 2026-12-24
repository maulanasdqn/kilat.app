use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post::{
    Post, PostClaim, PostDraft, PostProduct, PostProof, PostState, PostVersion, PostWords,
};
use kilat_core::domain::post_port::PostRepository;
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

fn build_draft() -> PostDraft {
    PostDraft {
        ad_id: Some(Uuid::new_v4()),
        idea: None,
        product: PostProduct {
            id: Some(Uuid::new_v4()),
            title: "House Blend".to_string(),
            price: Some(1_400),
            currency: "USD".to_string(),
            ..PostProduct::default()
        },
        language: "German".to_string(),
    }
}

fn build_ready(post: Post) -> Post {
    Post {
        before: Some(PostVersion {
            words: PostWords::default(),
            claims: Vec::new(),
        }),
        state: PostState::Ready,
        words: PostWords {
            first_line: "Montag geröstet".to_string(),
            text: "Jede Tüte".to_string(),
            last_line: String::new(),
        },
        claims: vec![PostClaim {
            sentence: "Jede Tüte".to_string(),
            true_sentence: None,
            is_own: true,
            needs_link: false,
        }],
        proofs: vec![PostProof {
            sentence: "Montag geröstet".to_string(),
            link: Some("https://glow.com".to_string()),
        }],
        change_count: 2,
        used_at: Some(Utc::now()),
        ..post
    }
}

#[tokio::test]
async fn save_and_count_posts() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let since = Utc::now() - Duration::days(1);
    let create = || async {
        let created = posts.create_post(owner, &build_draft()).await;
        created.expect("The post did not save.")
    };
    let count = || async {
        let count = posts.count_posts(owner, since).await;
        count.expect("The posts have no count.")
    };
    let first = create().await;
    assert_eq!(first.state, PostState::Writing);
    assert_eq!(first.product, build_ready(first.clone()).product);
    assert_eq!(count().await, 1);
    let saved = posts.save_post(&first.clone().build_failed()).await;
    saved.expect("The post did not change.");
    assert_eq!(count().await, 0);
    let ready = build_ready(create().await);
    let saved = posts.save_post(&ready).await;
    saved.expect("The post did not change.");
    assert_eq!(count().await, 1);
    let found = posts.find_post(owner, ready.id).await;
    let found = found
        .expect("The post was not read.")
        .expect("The saved post is not in the list.");
    assert_eq!((&found.words, &found.claims), (&ready.words, &ready.claims));
    assert_eq!((&found.proofs, found.change_count), (&ready.proofs, 2));
    assert_eq!(found.before, ready.before);
    assert!(found.used_at.is_some());
    let other = posts.find_post(Uuid::new_v4(), ready.id).await;
    assert!(other.expect("The post was not read.").is_none());
    let rows = posts.list_posts(owner).await;
    assert_eq!(rows.expect("The posts were not read.").len(), 2);
}

#[tokio::test]
async fn delete_and_count_posts() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let since = Utc::now() - Duration::days(1);
    let mut rows = Vec::new();
    for _ in 0..2 {
        let created = posts.create_post(owner, &build_draft()).await;
        rows.push(created.expect("The post did not save."));
    }
    let ready = build_ready(rows[0].clone());
    let saved = posts.save_post(&ready).await;
    saved.expect("The post did not change.");
    let count = || async {
        let list = posts.list_posts(owner).await;
        let list = list.expect("The posts were not read.").len();
        let count = posts.count_posts(owner, since).await;
        (list, count.expect("The posts have no count."))
    };
    for (person, row, wanted) in [
        (Uuid::new_v4(), &rows[0], (2, 2)),
        (owner, &rows[0], (1, 2)),
        (owner, &rows[1], (0, 1)),
    ] {
        let deleted = posts.delete_post(person, row.id).await;
        deleted.expect("The post was not deleted.");
        assert_eq!(count().await, wanted);
    }
    let saved = posts.save_post(&ready).await;
    saved.expect("The post did not change.");
    assert_eq!(count().await, (0, 1));
}
