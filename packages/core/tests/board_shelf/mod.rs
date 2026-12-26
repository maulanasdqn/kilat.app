use kilat_core::adapter::surreal::{SurrealConfig, SurrealFolderRepository, SurrealStore};
use kilat_core::domain::bookmark::{Bookmark, BookmarkCopy, BookmarkDraft, BookmarkKind};
use kilat_core::domain::folder::{Folder, FolderDraft};
use kilat_core::domain::folder_port::{BookmarkRepository, FolderRepository};
use uuid::Uuid;

pub async fn connect_store() -> Option<SurrealStore> {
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

#[allow(dead_code)]
pub fn build_copy(kind: BookmarkKind, target_id: Uuid) -> BookmarkCopy {
    BookmarkCopy {
        details: BookmarkDraft {
            kind,
            target_id,
            title: "Glossier".into(),
            image_url: Some("https://cdn.example.com/a.png".into()),
            link: None,
        },
        image_key: None,
        ad: None,
    }
}

pub async fn create_test_folder(folders: &SurrealFolderRepository, tenant_id: Uuid) -> Folder {
    let draft = FolderDraft {
        name: "Skincare".into(),
    };
    folders
        .create_folder(tenant_id, &draft)
        .await
        .expect("Could not create the folder.")
}

pub async fn save_test_bookmark(
    folders: &SurrealFolderRepository,
    folder: &Folder,
    copy: &BookmarkCopy,
) -> Bookmark {
    folders
        .save_bookmark(folder, copy)
        .await
        .expect("Could not save the bookmark.")
}

pub async fn delete_test_bookmark(
    folders: &SurrealFolderRepository,
    folder: &Folder,
    bookmark_id: Uuid,
) -> Option<Bookmark> {
    folders
        .delete_bookmark(folder, bookmark_id)
        .await
        .expect("Could not delete the bookmark.")
}
