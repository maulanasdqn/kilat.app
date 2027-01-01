use kilat_core::adapter::memory::MemoryPostRepository;
use kilat_core::adapter::surreal::{SurrealConfig, SurrealPostRepository, SurrealStore};
use kilat_core::domain::post::{Post, PostProduct};
use kilat_core::domain::post_list::{PostGroup, PostSearch};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use serde_json::{json, Value};
use uuid::Uuid;

const ALL: [PostGroup; 4] = [
    PostGroup::All,
    PostGroup::Ready,
    PostGroup::Planned,
    PostGroup::WentOut,
];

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

fn list_changes() -> Vec<(&'static str, Value)> {
    let build_plan = |day| json!({ "places": ["x"], "goes_out_at": day, "time_zone": "UTC" });
    let build_posted = |day| json!([{ "place": "x", "posted_at": day }]);
    let claims = json!([{ "sentence": "We sold 900.", "true_sentence": null }]);
    vec![
        ("Ready one", json!({ "state": "ready" })),
        (
            "Needs a check",
            json!({ "state": "ready", "claims": claims }),
        ),
        ("Failed", json!({ "state": "failed" })),
        (
            "Late plan",
            json!({ "plan": build_plan("2026-12-30T10:00:00Z") }),
        ),
        (
            "First plan",
            json!({ "plan": build_plan("2026-12-28T10:00:00Z") }),
        ),
        (
            "Out in May",
            json!({ "posted": build_posted("2026-05-02T10:00:00.5Z") }),
        ),
        ("Used in July", json!({ "used_at": "2026-07-02T10:00:00Z" })),
        (
            "Out in June",
            json!({ "posted": build_posted("2026-06-02T10:00:00Z") }),
        ),
        (
            "Goes out again",
            json!({ "posted": build_posted("2026-06-03T10:00:00Z"),
                "plan": build_plan("2026-12-29T10:00:00Z") }),
        ),
    ]
}

fn build_draft() -> PostDraft {
    PostDraft {
        ad_id: None,
        idea: None,
        theme: None,
        question_id: None,
        like_id: None,
        opening: None,
        angle: None,
        product: PostProduct {
            title: "Café Blend".to_string(),
            ..PostProduct::default()
        },
        language: "English".to_string(),
        copy_of: None,
        article: None,
    }
}

async fn save_posts(posts: &dyn PostRepository, owner: Uuid) {
    for (line, change) in list_changes() {
        let draft = build_draft();
        let post = posts.create_post(owner, &draft).await;
        let post = post.expect("The post was not created.");
        let mut post = serde_json::to_value(post).expect("The post is not valid.");
        post["words"] = json!({ "first_line": line, "text": "Our beans.", "last_line": "" });
        for (name, value) in change.as_object().expect("The change is not an object.") {
            post[name] = value.clone();
        }
        let post: Post = serde_json::from_value(post).expect("The post is not valid.");
        let saved = posts.save_post(&post).await;
        saved.expect("The post was not saved.");
    }
}

async fn list_lines(
    posts: &dyn PostRepository,
    owner: Uuid,
    filter: (PostGroup, &str),
) -> Vec<String> {
    let search = PostSearch::parse(filter.1);
    let rows = posts.list_group(owner, (filter.0, &search), 20).await;
    let rows = rows.expect("The posts did not load.");
    let counts = posts.count_groups(owner, &search).await;
    let counts = counts.expect("The counts did not load.");
    assert_eq!(rows.len(), counts.count_group(filter.0));
    rows.into_iter().map(|post| post.words.first_line).collect()
}

#[tokio::test]
async fn list_groups_like_memory() {
    let Some(store) = connect_store().await else {
        return;
    };
    let (owner, other) = (Uuid::new_v4(), Uuid::new_v4());
    let (stored, memory) = (
        SurrealPostRepository::new(store),
        MemoryPostRepository::default(),
    );
    let both: [&dyn PostRepository; 2] = [&stored, &memory];
    for posts in both {
        save_posts(posts, owner).await;
        save_posts(posts, other).await;
        let ready = list_lines(posts, owner, (PostGroup::Ready, "")).await;
        assert_eq!(ready, ["Needs a check", "Failed", "Ready one"]);
        let planned = list_lines(posts, owner, (PostGroup::Planned, "")).await;
        assert_eq!(planned, ["First plan", "Goes out again", "Late plan"]);
        let out = list_lines(posts, owner, (PostGroup::WentOut, "")).await;
        assert_eq!(out, ["Used in July", "Out in June", "Out in May"]);
        let counts = posts.count_groups(owner, &PostSearch::parse("")).await;
        let counts = counts.expect("The counts did not load.");
        assert_eq!((counts.ready, counts.failed), (2, 1));
        let all = list_lines(posts, owner, (PostGroup::All, "")).await;
        assert_eq!((all.len(), all[0].as_str()), (9, "Goes out again"));
        let found = list_lines(posts, owner, (PostGroup::All, "CAFÉ out june")).await;
        assert_eq!(found, ["Out in June"]);
        for group in ALL {
            assert!(list_lines(posts, owner, (group, "tea")).await.is_empty());
        }
    }
}

#[tokio::test]
async fn list_posts_of_ads() {
    let Some(store) = connect_store().await else {
        return;
    };
    let posts = SurrealPostRepository::new(store);
    let (owner, ad_id) = (Uuid::new_v4(), Uuid::new_v4());
    let mut made = Vec::new();
    for source in [Some(ad_id), None, Some(Uuid::new_v4()), Some(ad_id)] {
        let draft = PostDraft {
            ad_id: source,
            ..build_draft()
        };
        let post = posts.create_post(owner, &draft).await;
        made.push(post.expect("The post was not created."));
    }
    let ads = [ad_id];
    let found = posts
        .list_ad_posts(owner, &ads)
        .await
        .expect("The posts did not load.");
    let ids: Vec<Uuid> = found.iter().map(|post| post.id).collect();
    assert_eq!(ids, [made[3].id, made[0].id]);
    let other = posts.list_ad_posts(Uuid::new_v4(), &ads).await;
    assert!(other.expect("The posts did not load.").is_empty());
}
