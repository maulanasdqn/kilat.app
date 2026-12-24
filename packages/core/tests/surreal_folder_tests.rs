use kilat_core::adapter::surreal::{SurrealConfig, SurrealFolderRepository, SurrealStore};
use kilat_core::domain::folder::{Bookmark, BookmarkDraft, BookmarkKind, Folder, FolderDraft};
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

async fn create_test_folder(folders: &SurrealFolderRepository, tenant_id: Uuid) -> Folder {
    let draft = FolderDraft {
        name: "Skincare".into(),
    };
    folders
        .create_folder(tenant_id, &draft)
        .await
        .expect("Could not create the folder.")
}

async fn save_test_bookmark(
    folders: &SurrealFolderRepository,
    folder: &Folder,
    draft: &BookmarkDraft,
) -> Bookmark {
    folders
        .save_bookmark(folder, draft)
        .await
        .expect("Could not save the bookmark.")
}

async fn delete_test_bookmark(
    folders: &SurrealFolderRepository,
    folder: &Folder,
    bookmark_id: Uuid,
) -> Option<Bookmark> {
    folders
        .delete_bookmark(folder, bookmark_id)
        .await
        .expect("Could not delete the bookmark.")
}

#[tokio::test]
async fn save_keeps_one_bookmark() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let folder = create_test_folder(&folders, tenant_id).await;
    let shop = build_bookmark(BookmarkKind::Shop, Uuid::new_v4());
    let first = save_test_bookmark(&folders, &folder, &shop).await;
    let again = save_test_bookmark(&folders, &folder, &shop).await;
    assert_eq!(first.id, again.id);
    let ad = build_bookmark(BookmarkKind::Ad, Uuid::new_v4());
    save_test_bookmark(&folders, &folder, &ad).await;
    let listed = folders
        .list_folders(tenant_id)
        .await
        .expect("Could not list the folders.");
    assert_eq!(listed[0].bookmark_count, 2);
    let bookmarks = folders
        .list_bookmarks(&folder)
        .await
        .expect("Could not list the bookmarks.");
    assert_eq!(bookmarks.len(), 2);
}

#[tokio::test]
async fn delete_removes_bookmarks() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let folder = create_test_folder(&folders, tenant_id).await;
    let shop = build_bookmark(BookmarkKind::Shop, Uuid::new_v4());
    let first = save_test_bookmark(&folders, &folder, &shop).await;
    let removed = delete_test_bookmark(&folders, &folder, first.id).await;
    assert_eq!(
        removed.map(|row| row.details.kind),
        Some(BookmarkKind::Shop)
    );
    assert!(delete_test_bookmark(&folders, &folder, first.id)
        .await
        .is_none());
    folders
        .delete_folder(&folder)
        .await
        .expect("Could not delete the folder.");
    let found = folders
        .find_folder(tenant_id, folder.id)
        .await
        .expect("Could not find the folder.");
    assert!(found.is_none());
    let other = folders
        .find_folder(Uuid::new_v4(), folder.id)
        .await
        .expect("Could not find the folder for another tenant.");
    assert!(other.is_none());
}
