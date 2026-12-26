use std::cmp::Reverse;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::folder_repo::MemoryFolderRepository;
use super::lock;
use crate::domain::board_answer::{AnswerDraft, AnswerKind, BoardAnswer};
use crate::domain::bookmark::{Bookmark, BookmarkCopy, SavedRef};
use crate::domain::folder::Folder;
use crate::domain::folder_port::{AnswerRepository, BookmarkRepository, FolderRepository};
use crate::domain::port::Result;

fn is_same_target(row: &Bookmark, folder_id: Uuid, copy: &BookmarkCopy) -> bool {
    row.folder_id == folder_id
        && row.details.kind == copy.details.kind
        && row.details.target_id == copy.details.target_id
}

impl MemoryFolderRepository {
    fn update_bookmark(&self, id: Uuid, update: impl FnOnce(&mut Bookmark)) {
        if let Some(row) = lock(&self.bookmarks).iter_mut().find(|row| row.id == id) {
            update(row);
        }
    }
}

#[async_trait]
impl BookmarkRepository for MemoryFolderRepository {
    async fn save_bookmark(&self, folder: &Folder, copy: &BookmarkCopy) -> Result<Bookmark> {
        let mut rows = lock(&self.bookmarks);
        let found = rows
            .iter()
            .position(|row| is_same_target(row, folder.id, copy));
        let previous = found.map(|position| rows.remove(position));
        let id = previous.as_ref().map_or_else(Uuid::new_v4, |row| row.id);
        let was_deleted = lock(&self.deleted).remove(&id).is_some();
        let kept = previous.filter(|_| !was_deleted);
        let bookmark = Bookmark {
            id,
            folder_id: folder.id,
            details: copy.details.clone(),
            image_key: copy.image_key.clone(),
            ad: copy.ad.clone(),
            created_at: kept.as_ref().map_or_else(Utc::now, |row| row.created_at),
            note: kept.and_then(|row| row.note),
        };
        rows.push(bookmark.clone());
        Ok(bookmark)
    }

    async fn list_bookmarks(&self, folder: &Folder) -> Result<Vec<Bookmark>> {
        let deleted = lock(&self.deleted);
        let mut rows: Vec<Bookmark> = lock(&self.bookmarks)
            .iter()
            .filter(|row| row.folder_id == folder.id && !deleted.contains_key(&row.id))
            .cloned()
            .collect();
        rows.sort_by_key(|row| Reverse(row.created_at));
        Ok(rows)
    }

    async fn list_saved(&self, tenant_id: Uuid) -> Result<Vec<SavedRef>> {
        let mut saved = Vec::new();
        for folder in self.list_folders(tenant_id).await? {
            let rows = self.list_bookmarks(&folder).await?;
            saved.extend(rows.iter().map(|row| SavedRef {
                id: row.id,
                folder_id: row.folder_id,
                kind: row.details.kind,
                target_id: row.details.target_id,
            }));
        }
        Ok(saved)
    }

    async fn delete_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        let rows = self.list_bookmarks(folder).await?;
        let found = rows.into_iter().find(|row| row.id == id);
        if found.is_some() {
            lock(&self.deleted).insert(id, Utc::now());
        }
        Ok(found)
    }

    async fn restore_bookmark(&self, folder: &Folder, id: Uuid) -> Result<Option<Bookmark>> {
        lock(&self.deleted).remove(&id);
        let rows = self.list_bookmarks(folder).await?;
        Ok(rows.into_iter().find(|row| row.id == id))
    }

    async fn save_note(&self, bookmark: &Bookmark, note: Option<&str>) -> Result<()> {
        self.update_bookmark(bookmark.id, |row| row.note = note.map(str::to_string));
        Ok(())
    }

    async fn save_bookmark_image(&self, id: Uuid, key: &str) -> Result<()> {
        self.update_bookmark(id, |row| row.image_key = Some(key.to_string()));
        Ok(())
    }
}

#[async_trait]
impl AnswerRepository for MemoryFolderRepository {
    async fn save_answer(&self, draft: &AnswerDraft) -> Result<()> {
        if draft.kind == AnswerKind::Like {
            self.delete_like(draft.bookmark_id, draft.visitor_id)
                .await?;
        }
        let answer = BoardAnswer {
            id: Uuid::new_v4().to_string(),
            bookmark_id: draft.bookmark_id,
            visitor_id: draft.visitor_id,
            kind: draft.kind,
            name: draft.name.clone(),
            text: draft.text.clone(),
            created_at: Utc::now(),
        };
        lock(&self.answers).push((draft.folder_id, answer));
        Ok(())
    }

    async fn delete_like(&self, bookmark_id: Uuid, visitor_id: Uuid) -> Result<()> {
        lock(&self.answers).retain(|(_, row)| {
            row.kind != AnswerKind::Like
                || row.bookmark_id != bookmark_id
                || row.visitor_id != visitor_id
        });
        Ok(())
    }

    async fn list_answers(&self, folder_id: Uuid) -> Result<Vec<BoardAnswer>> {
        let rows = lock(&self.answers);
        let owned = rows.iter().filter(|(folder, _)| *folder == folder_id);
        Ok(owned.map(|(_, row)| row.clone()).collect())
    }
}
