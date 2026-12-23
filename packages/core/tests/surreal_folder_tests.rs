use kilat_core::adapter::surreal::{SurrealConfig, SurrealFolderRepository, SurrealStore};
use kilat_core::domain::folder::{BookmarkDraft, BookmarkKind, FolderDraft};
use kilat_core::domain::folder_port::FolderRepository;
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
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_bookmark(kind: BookmarkKind, target_id: Uuid) -> BookmarkDraft {
    BookmarkDraft {
        kind,
        target_id,
        title: "Glossier".into(),
        image_url: Some("https://cdn.example.com/a.png".into()),
        link: None,
    }
}

#[tokio::test]
async fn saves_bookmarks_in_folders() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let folder = folders
        .create_folder(
            tenant_id,
            &FolderDraft {
                name: "Skincare".into(),
            },
        )
        .await
        .expect("Create failed.");
    let target_id = Uuid::new_v4();
    let first = folders
        .save_bookmark(&folder, &build_bookmark(BookmarkKind::Shop, target_id))
        .await
        .expect("Save failed.");
    let again = folders
        .save_bookmark(&folder, &build_bookmark(BookmarkKind::Shop, target_id))
        .await
        .expect("Save failed.");
    assert_eq!(first.id, again.id);
    folders
        .save_bookmark(&folder, &build_bookmark(BookmarkKind::Ad, Uuid::new_v4()))
        .await
        .expect("Save failed.");
    let listed = folders.list_folders(tenant_id).await.expect("List failed.");
    assert_eq!(listed[0].bookmark_count, 2);
    assert_eq!(
        folders
            .list_bookmarks(&folder)
            .await
            .expect("List failed.")
            .len(),
        2
    );
    let removed = folders
        .delete_bookmark(&folder, first.id)
        .await
        .expect("Delete failed.");
    assert_eq!(
        removed.map(|row| row.details.kind),
        Some(BookmarkKind::Shop)
    );
    assert!(folders
        .delete_bookmark(&folder, first.id)
        .await
        .expect("Delete failed.")
        .is_none());
    folders
        .delete_folder(&folder)
        .await
        .expect("Delete failed.");
    assert!(folders
        .find_folder(tenant_id, folder.id)
        .await
        .expect("Find failed.")
        .is_none());
    let other = folders
        .find_folder(Uuid::new_v4(), folder.id)
        .await
        .expect("Find failed.");
    assert!(other.is_none());
}
