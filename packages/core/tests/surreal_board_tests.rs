#[allow(dead_code)]
mod board_shelf;

use board_shelf::{
    build_copy, connect_store, create_test_folder, delete_test_bookmark, save_test_bookmark,
};
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::board_answer::{AnswerDraft, AnswerKind};
use kilat_core::domain::bookmark::BookmarkKind;
use kilat_core::domain::folder::Folder;
use kilat_core::domain::folder_port::{AnswerRepository, BookmarkRepository, FolderRepository};
use serde_json::{json, Value};
use uuid::Uuid;

const OLD_DELETE: &str = "UPDATE bookmarks SET deleted_at = time::now() - 2d WHERE deleted_at";

fn build_answer(folder: &Folder, bookmark_id: Uuid, kind: AnswerKind) -> AnswerDraft {
    AnswerDraft {
        folder_id: folder.id,
        bookmark_id,
        visitor_id: Uuid::nil(),
        kind,
        name: None,
        text: (kind == AnswerKind::Comment).then(|| "Good".to_string()),
    }
}

async fn find_last(folders: &SurrealFolderRepository, tenant_id: Uuid) -> Option<Uuid> {
    let found = folders.find_last_folder(tenant_id).await;
    found
        .expect("Could not find the last board.")
        .map(|row| row.id)
}

#[tokio::test]
async fn find_last_used_board() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let tenant_id = Uuid::new_v4();
    assert_eq!(find_last(&folders, tenant_id).await, None);
    let first = create_test_folder(&folders, tenant_id).await;
    let second = create_test_folder(&folders, tenant_id).await;
    assert_eq!(find_last(&folders, tenant_id).await, Some(second.id));
    let copy = build_copy(BookmarkKind::Shop, Uuid::new_v4());
    save_test_bookmark(&folders, &first, &copy).await;
    assert_eq!(find_last(&folders, tenant_id).await, Some(first.id));
    folders
        .delete_folder(&first)
        .await
        .expect("Could not delete the first board.");
    assert_eq!(find_last(&folders, tenant_id).await, Some(second.id));
    let saved = folders
        .list_saved(tenant_id)
        .await
        .expect("Could not list the saved items.");
    assert!(saved.is_empty());
}

#[tokio::test]
async fn save_restores_note() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let folder = create_test_folder(&folders, Uuid::new_v4()).await;
    let copy = build_copy(BookmarkKind::Shop, Uuid::new_v4());
    let saved = save_test_bookmark(&folders, &folder, &copy).await;
    folders
        .save_note(&saved, Some("Show the roast date"))
        .await
        .expect("Could not save the note.");
    let again = save_test_bookmark(&folders, &folder, &copy).await;
    assert_eq!(again.note.as_deref(), Some("Show the roast date"));
    delete_test_bookmark(&folders, &folder, saved.id).await;
    let restored = folders
        .restore_bookmark(&folder, saved.id)
        .await
        .expect("Could not restore the bookmark.");
    let restored = restored.expect("The bookmark did not come back.");
    assert_eq!(restored.note.as_deref(), Some("Show the roast date"));
    assert_eq!(restored.created_at, saved.created_at);
    delete_test_bookmark(&folders, &folder, saved.id).await;
    let fresh = save_test_bookmark(&folders, &folder, &copy).await;
    assert_eq!((fresh.id, fresh.note), (saved.id, None));
}

#[tokio::test]
async fn open_one_shared_board() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store);
    let folder = create_test_folder(&folders, Uuid::new_v4()).await;
    create_test_folder(&folders, Uuid::new_v4()).await;
    let share = |token| folders.save_share_token(&folder, token);
    share(Some("secret"))
        .await
        .expect("Could not save the link.");
    let find = || folders.find_shared_folder("secret");
    let found = find().await.expect("Could not read the shared board.");
    assert_eq!(found.map(|row| row.id), Some(folder.id));
    share(None).await.expect("Could not close the link.");
    let closed = find().await.expect("Could not read the closed board.");
    assert!(closed.is_none());
    let empty = folders.find_shared_folder("").await;
    assert!(empty.expect("Could not read an empty link.").is_none());
}

#[tokio::test]
async fn save_counts_one_like() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store.clone());
    let folder = create_test_folder(&folders, Uuid::new_v4()).await;
    let copy = build_copy(BookmarkKind::Shop, Uuid::new_v4());
    let saved = save_test_bookmark(&folders, &folder, &copy).await;
    for kind in [AnswerKind::Like, AnswerKind::Like, AnswerKind::Comment] {
        let draft = build_answer(&folder, saved.id, kind);
        let answer = folders.save_answer(&draft).await;
        answer.expect("Could not save the answer.");
    }
    let count = || async {
        let rows = folders.list_answers(folder.id).await;
        rows.expect("Could not list the answers.").len()
    };
    assert_eq!(count().await, 2);
    folders
        .delete_like(saved.id, Uuid::nil())
        .await
        .expect("Could not delete the like.");
    assert_eq!(count().await, 1);
    delete_test_bookmark(&folders, &folder, saved.id).await;
    store
        .run(OLD_DELETE, Value::Null)
        .await
        .expect("Could not change the delete time.");
    store
        .save_schema()
        .await
        .expect("The schema did not save. Read the SurrealDB error.");
    assert_eq!(count().await, 0);
    let restored = folders.restore_bookmark(&folder, saved.id).await;
    assert!(restored.expect("Could not read the bookmark.").is_none());
}

#[tokio::test]
async fn delete_old_boards() {
    let Some(store) = connect_store().await else {
        return;
    };
    let folders = SurrealFolderRepository::new(store.clone());
    let tenant_id = Uuid::new_v4();
    let folder = create_test_folder(&folders, tenant_id).await;
    let saved = folders.delete_folder(&folder).await;
    saved.expect("Could not delete the board.");
    let restored = folders.restore_folder(tenant_id, folder.id).await;
    assert!(restored.expect("Could not restore the board.").is_some());
    let other = folders.restore_folder(Uuid::new_v4(), folder.id).await;
    assert!(other.expect("Could not read the other tenant.").is_none());
    let old = "UPDATE folders SET deleted_at = time::now() - 2d WHERE tenant_id = $tenant_id";
    let update = store.run(old, json!({ "tenant_id": tenant_id })).await;
    update.expect("Could not change the delete time.");
    let schema = store.save_schema().await;
    schema.expect("The schema did not save. Read the SurrealDB error.");
    let gone = folders.restore_folder(tenant_id, folder.id).await;
    assert!(gone.expect("Could not read the old board.").is_none());
}
