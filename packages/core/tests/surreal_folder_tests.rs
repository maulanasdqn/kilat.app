mod board_shelf;

use board_shelf::{
    build_copy, connect_store, create_test_folder, delete_test_bookmark, save_test_bookmark,
};
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::bookmark::BookmarkKind;
use kilat_core::domain::folder_port::{BookmarkRepository, FolderRepository};
use uuid::Uuid;

#[tokio::test]
async fn save_keeps_one_bookmark() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let folder = create_test_folder(&folders, tenant_id).await;
    let shop = build_copy(BookmarkKind::Shop, Uuid::new_v4());
    let first = save_test_bookmark(&folders, &folder, &shop).await;
    let again = save_test_bookmark(&folders, &folder, &shop).await;
    assert_eq!(first.id, again.id);
    let ad = build_copy(BookmarkKind::Ad, Uuid::new_v4());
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
    let shop = build_copy(BookmarkKind::Shop, Uuid::new_v4());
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
