use chrono::{SubsecRound, Utc};
use kilat_core::adapter::surreal::{SurrealBlogRepository, SurrealConfig, SurrealStore};
use kilat_core::domain::blog::{BlogHome, BlogLink, BlogRepository, BlogStart};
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

fn build_home() -> BlogHome {
    BlogHome {
        address: "https://northbeam.example".to_string(),
        api: "https://northbeam.example/wp-json".to_string(),
        approve_page: None,
    }
}

fn build_blog_link(workspace_id: Uuid) -> BlogLink {
    BlogLink {
        workspace_id,
        home: build_home(),
        user: "sam".to_string(),
        secret: "closed".to_string(),
        linked_by: Some(Uuid::new_v4()),
        linked_at: Utc::now().trunc_subsecs(3),
        is_lost: false,
    }
}

async fn find_saved_link(blogs: &SurrealBlogRepository, workspace_id: Uuid) -> Option<BlogLink> {
    blogs
        .find_link(workspace_id)
        .await
        .expect("The database reads it.")
}

#[tokio::test]
async fn save_blog_login() {
    let Some(store) = connect_store().await else {
        return;
    };
    let blogs = SurrealBlogRepository::new(store);
    let workspace_id = Uuid::new_v4();
    let link = build_blog_link(workspace_id);
    blogs
        .save_link(&link)
        .await
        .expect("The database saves it.");
    let found = find_saved_link(&blogs, workspace_id).await;
    assert_eq!(found.as_ref(), Some(&link));
    let old = BlogLink {
        secret: "older".to_string(),
        ..link.clone()
    };
    blogs
        .set_link_lost(&old)
        .await
        .expect("The database runs it.");
    let found = find_saved_link(&blogs, workspace_id).await;
    assert!(found.is_some_and(|link| !link.is_lost));
    blogs
        .set_link_lost(&link)
        .await
        .expect("The database runs it.");
    let found = find_saved_link(&blogs, workspace_id).await;
    assert!(found.is_some_and(|link| link.is_lost));
    blogs
        .delete_link(workspace_id)
        .await
        .expect("The database deletes it.");
    let found = find_saved_link(&blogs, workspace_id).await;
    assert_eq!(found, None);
}

#[tokio::test]
async fn use_start_once() {
    let Some(store) = connect_store().await else {
        return;
    };
    let blogs = SurrealBlogRepository::new(store);
    let start = BlogStart {
        key: "a-b_c".to_string(),
        workspace_id: Uuid::new_v4(),
        person_id: None,
        home: build_home(),
        started_at: Utc::now().trunc_subsecs(3),
    };
    blogs
        .save_start(&start)
        .await
        .expect("The database saves it.");
    let taken = blogs
        .take_start("a-b_c")
        .await
        .expect("The database reads it.");
    assert_eq!(taken, Some(start));
    let taken = blogs
        .take_start("a-b_c")
        .await
        .expect("The database reads it.");
    assert_eq!(taken, None);
}
