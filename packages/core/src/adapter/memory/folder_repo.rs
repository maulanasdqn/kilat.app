use std::cmp::Reverse;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::lock;
use crate::domain::folder::{Bookmark, BookmarkDraft, Folder, FolderDraft};
use crate::domain::folder_port::FolderRepository;
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryFolderRepository {
    folders: Mutex<Vec<Folder>>,
    bookmarks: Mutex<Vec<Bookmark>>,
}

impl MemoryFolderRepository {
    fn count_bookmarks(&self, folder_id: Uuid) -> i64 {
        let count = lock(&self.bookmarks)
            .iter()
            .filter(|row| row.folder_id == folder_id)
            .count();
        i64::try_from(count).unwrap_or(i64::MAX)
    }

    fn build_counted(&self, folder: &Folder) -> Folder {
        Folder {
            bookmark_count: self.count_bookmarks(folder.id),
            ..folder.clone()
        }
    }
}

fn is_same_target(row: &Bookmark, folder_id: Uuid, draft: &BookmarkDraft) -> bool {
    row.folder_id == folder_id
        && row.details.kind == draft.kind
        && row.details.target_id == draft.target_id
}

#[async_trait]
impl FolderRepository for MemoryFolderRepository {
    async fn create_folder(&self, tenant_id: Uuid, draft: &FolderDraft) -> Result<Folder> {
        let folder = Folder {
            id: Uuid::new_v4(),
            tenant_id,
            name: draft.name.clone(),
            bookmark_count: 0,
            created_at: Utc::now(),
        };
        lock(&self.folders).push(folder.clone());
        Ok(folder)
    }

    async fn list_folders(&self, tenant_id: Uuid) -> Result<Vec<Folder>> {
        let rows: Vec<Folder> = lock(&self.folders)
            .iter()
            .filter(|row| row.tenant_id == tenant_id)
            .cloned()
            .collect();
        let mut folders: Vec<Folder> = rows.iter().map(|row| self.build_counted(row)).collect();
        folders.sort_by_key(|row| Reverse(row.created_at));
        Ok(folders)
    }

    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        let found = lock(&self.folders)
            .iter()
            .find(|row| row.tenant_id == tenant_id && row.id == id)
            .cloned();
        Ok(found.map(|row| self.build_counted(&row)))
    }

    async fn delete_folder(&self, folder: &Folder) -> Result<()> {
        lock(&self.bookmarks).retain(|row| row.folder_id != folder.id);
        lock(&self.folders).retain(|row| row.id != folder.id);
        Ok(())
    }

    async fn save_bookmark(&self, folder: &Folder, draft: &BookmarkDraft) -> Result<Bookmark> {
        let mut rows = lock(&self.bookmarks);
        let found = rows
            .iter()
            .position(|row| is_same_target(row, folder.id, draft));
        let previous = found.map(|position| rows.remove(position));
        let bookmark = Bookmark {
            id: previous.as_ref().map_or_else(Uuid::new_v4, |row| row.id),
            folder_id: folder.id,
            details: draft.clone(),
            created_at: previous.map_or_else(Utc::now, |row| row.created_at),
        };
        rows.push(bookmark.clone());
        Ok(bookmark)
    }

    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>> {
        let mut rows: Vec<Bookmark> = lock(&self.bookmarks)
            .iter()
            .filter(|row| row.folder_id == folder.id)
            .cloned()
            .collect();
        rows.sort_by_key(|row| Reverse(row.created_at));
        Ok(rows)
    }

    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let mut rows = lock(&self.bookmarks);
        let found = rows
            .iter()
            .position(|row| row.folder_id == folder.id && row.id == id);
        Ok(found.map(|position| rows.remove(position)))
    }
}
