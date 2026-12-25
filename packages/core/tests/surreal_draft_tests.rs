use chrono::Utc;
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealMoveRepository, SurrealPostRepository, SurrealStore,
};
use kilat_core::application::account_move::build_moved;
use kilat_core::application::draft_move::{build_moved_posts, MovedFiles};
use kilat_core::domain::moved_work::WorkFile;
use kilat_core::domain::old_account::OldWorkspace;
use kilat_core::domain::post_port::PostRepository;
use serde_json::{json, Value};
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

fn build_draft(place: u128, kind: &str) -> Value {
    let now = Utc::now();
    let posts: Vec<Value> = [("instagram", 1), ("facebook", 1), ("instagram", 3)]
        .iter()
        .map(|(channel, days)| {
            json!({ "channel": channel, "is_out": false, "planned_by": "aB3xK9",
                "at": now + chrono::Duration::days(*days) })
        })
        .collect();
    let posts = if kind == "carousel" {
        posts
    } else {
        Vec::new()
    };
    json!({ "id": Uuid::from_u128(place), "kind": kind, "title": "Fresh beans",
        "text": "We roast.", "files": ["a.png"], "posts": posts, "created_at": now })
}

fn build_old(drafts: &[Value]) -> OldWorkspace {
    let now = Utc::now();
    let row = json!({
        "id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001", "time_zone": "Europe/Berlin",
        "created_at": now,
        "people": [{"id": "aB3xK9", "email": "mara@example.com", "password_hash": null,
            "is_confirmed": true, "is_closed": false, "has_second_step": false, "created_at": now}],
        "waiting": {}, "drafts": drafts
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

fn build_files() -> MovedFiles {
    let file = WorkFile {
        key: "images/a".to_string(),
        name: "picture.png".to_string(),
    };
    MovedFiles::from([("a.png".to_string(), file)])
}

#[tokio::test]
async fn move_drafts_again() {
    let Some(store) = connect_store().await else {
        return;
    };
    let moves = SurrealMoveRepository::new(store.clone());
    let posts = SurrealPostRepository::new(store);
    let all = [build_draft(1, "linkedin"), build_draft(2, "carousel")];
    for drafts in [&all[..], &all[1..]] {
        let old = build_old(drafts);
        let account = build_moved(&old).expect("The workspace has a person.");
        let rows = build_moved_posts(&old, &build_files());
        let saved = moves.save_posts(old.id, &rows).await;
        saved.expect("The posts did not move.");
        let saved = moves.save_workspace(&account).await;
        saved.expect("The move stopped.");
        let numbers = moves.count_numbers(old.id).await;
        let numbers = numbers.expect("The count stopped.");
        assert_eq!(numbers, old.count_numbers());
        assert_eq!(
            (
                numbers.drafts,
                numbers.planned_posts,
                numbers.planned_places
            ),
            (drafts.len() as i64, 2, 3)
        );
        for row in rows {
            let found = posts.find_post(old.id, row.id).await;
            let found = found.expect("The post did not load.");
            let found = found.expect("The post did not move.");
            assert_eq!((found.moved, found.words), (row.moved, row.words));
            assert_eq!(found.plan.is_some(), row.plan.is_some());
        }
    }
}

#[tokio::test]
async fn delete_moved_post() {
    let Some(store) = connect_store().await else {
        return;
    };
    let old = build_old(&[build_draft(1, "linkedin")]);
    let moves = SurrealMoveRepository::new(store.clone());
    let posts = SurrealPostRepository::new(store);
    let rows = build_moved_posts(&old, &build_files());
    let saved = moves.save_posts(old.id, &rows).await;
    saved.expect("The posts did not move.");
    let mut post = rows[0].clone();
    post.words.text = "We roast each day.".to_string();
    posts
        .save_post(&post)
        .await
        .expect("The post did not save.");
    let found = posts.find_post(old.id, post.id).await;
    let found = found.expect("The post did not load.");
    let found = found.expect("The post is gone.");
    assert_eq!((found.words, found.moved), (post.words, post.moved));
    let since = Utc::now() - chrono::Duration::days(1);
    for _ in 0..2 {
        let count = posts.count_posts(old.id, since).await;
        assert_eq!(count.expect("The count stopped."), 0);
        let deleted = posts.delete_post(old.id, post.id).await;
        deleted.expect("The post did not go.");
    }
    let found = posts.find_post(old.id, post.id).await;
    assert_eq!(found.expect("The post did not load."), None);
}
