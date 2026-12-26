use chrono::{DateTime, Duration, Utc};
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post::{
    Post, PostClaim, PostProduct, PostProof, PostState, PostVersion, PostWords,
};
use kilat_core::domain::post_lesson::PostOpening;
use kilat_core::domain::post_plan::{OwnedPost, PlanTurn, PostPlace, PostPlan};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::post_video::VideoWords;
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
        like_id: Some(Uuid::from_u128(7)),
        opening: Some(PostOpening::Number),
        product: PostProduct {
            id: Some(Uuid::new_v4()),
            title: "House Blend".to_string(),
            price: Some(1_400),
            currency: "USD".to_string(),
            ..PostProduct::default()
        },
        language: "German".to_string(),
        ..PostDraft::default()
    }
}

fn build_ready(post: Post) -> Post {
    let ready = Post {
        kept_words: vec!["cheap".into()],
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
            is_own: true,
            ..PostClaim::build("Jede Tüte")
        }],
        proofs: vec![PostProof {
            sentence: "Montag geröstet".to_string(),
            link: Some("https://glow.com".to_string()),
        }],
        video: VideoWords {
            sentences: vec!["Eine Tüte".to_string()],
            claims: vec![PostClaim::build("Eine Tüte")],
        },
        change_count: 2,
        used_at: Some(Utc::now()),
        ..post
    };
    ready.build_place_words((PostPlace::X, PostWords::build_plain("Montag")))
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
    assert_eq!(found.place_words, ready.place_words);
    assert_eq!((found.used_at.is_some(), found.kept_words.len()), (true, 1));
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

async fn save_plan(posts: &SurrealPostRepository, post: &Post, moment: DateTime<Utc>) {
    let plan = PostPlan {
        places: vec![PostPlace::Instagram],
        goes_out_at: moment,
        time_zone: "Europe/Berlin".to_string(),
        ..PostPlan::default()
    };
    let planned = Post {
        plan: Some(plan),
        ..post.clone()
    };
    let saved = posts.save_post(&planned).await;
    saved.expect("The plan did not save.");
}

async fn take_due_posts(
    posts: &SurrealPostRepository,
    turn: PlanTurn,
    limits: (DateTime<Utc>, DateTime<Utc>),
) -> Vec<OwnedPost> {
    let taken = posts.take_due(turn, limits).await;
    taken.expect("The posts did not load.")
}

#[tokio::test]
async fn take_due_posts_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let created = posts.create_post(owner, &build_draft()).await;
    let post = build_ready(created.expect("The post did not save."));
    let now = Utc::now();
    let limits = (now - Duration::days(1), now);
    let save = |moment| save_plan(&posts, &post, moment);
    let take = |turn| take_due_posts(&posts, turn, limits);
    save(now + Duration::hours(1)).await;
    assert!(take(PlanTurn::Remind).await.is_empty());
    save(now - Duration::minutes(1)).await;
    let due = take(PlanTurn::Remind).await;
    assert_eq!((due.len(), due[0].workspace_id), (1, owner));
    assert_eq!(due[0].post.id, post.id);
    save(now - Duration::minutes(1)).await;
    assert!(take(PlanTurn::Remind).await.is_empty());
    assert_eq!(take(PlanTurn::ReadPrice).await.len(), 1);
    save(now - Duration::minutes(2)).await;
    assert_eq!(take(PlanTurn::Remind).await.len(), 1);
    let planned = posts.list_planned(owner).await;
    assert_eq!(planned.expect("The plans did not load.").len(), 1);
    save(now - Duration::minutes(3)).await;
    let deleted = posts.delete_post(owner, post.id).await;
    deleted.expect("The post did not go away.");
    assert!(take(PlanTurn::Remind).await.is_empty());
    let planned = posts.list_planned(owner).await;
    assert_eq!(planned.expect("The plans did not load."), Vec::new());
}
