use std::cmp::Reverse;
use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::card_news_repo::SavedNews;
use super::lock;
use crate::domain::added_ad::AddedAd;
use crate::domain::board_answer::BoardAnswer;
use crate::domain::bookmark::Bookmark;
use crate::domain::card_email::CardEmail;
use crate::domain::card_event::CardEvent;
use crate::domain::folder::{Folder, FolderDraft};
use crate::domain::folder_port::FolderRepository;
use crate::domain::port::Result;
use crate::domain::project::Project;
use crate::domain::project_card::ProjectCard;
use crate::domain::project_view::ProjectView;

#[derive(Debug, Clone)]
pub(super) struct OwnedProject {
    pub(super) workspace_id: Uuid,
    pub(super) last_number: i64,
    pub(super) project: Project,
}

impl OwnedProject {
    pub(super) fn is_open_in(&self, workspace_id: Uuid) -> bool {
        self.workspace_id == workspace_id && self.project.archived_at.is_none()
    }
}

#[derive(Default)]
pub struct MemoryFolderRepository {
    folders: Mutex<Vec<Folder>>,
    pub(super) bookmarks: Mutex<Vec<Bookmark>>,
    pub(super) projects: Mutex<Vec<OwnedProject>>,
    pub(super) cards: Mutex<Vec<ProjectCard>>,
    pub(super) events: Mutex<Vec<CardEvent>>,
    pub(super) news: Mutex<Vec<SavedNews>>,
    pub(super) emails: Mutex<Vec<(Uuid, CardEmail)>>,
    pub(super) closed: Mutex<Vec<(Uuid, crate::domain::next_email::ClosedAddress)>>,
    pub(super) postal: Mutex<HashMap<Uuid, String>>,
    pub(super) views: Mutex<HashMap<(Uuid, Uuid), ProjectView>>,
    pub(super) deleted: Mutex<HashMap<Uuid, DateTime<Utc>>>,
    pub(super) added: Mutex<Vec<AddedAd>>,
    pub(super) answers: Mutex<Vec<(Uuid, BoardAnswer)>>,
}

impl MemoryFolderRepository {
    fn count_bookmarks(&self, folder_id: Uuid) -> i64 {
        let deleted = lock(&self.deleted);
        let count = lock(&self.bookmarks)
            .iter()
            .filter(|row| row.folder_id == folder_id && !deleted.contains_key(&row.id))
            .count();
        i64::try_from(count).unwrap_or(i64::MAX)
    }

    fn build_counted(&self, folder: &Folder) -> Folder {
        Folder {
            bookmark_count: self.count_bookmarks(folder.id),
            ..folder.clone()
        }
    }

    fn find_live(&self, is_match: impl Fn(&Folder) -> bool) -> Vec<Folder> {
        let deleted = lock(&self.deleted).clone();
        let rows: Vec<Folder> = lock(&self.folders)
            .iter()
            .filter(|row| !deleted.contains_key(&row.id) && is_match(row))
            .cloned()
            .collect();
        rows.iter().map(|row| self.build_counted(row)).collect()
    }
}

#[async_trait]
impl FolderRepository for MemoryFolderRepository {
    async fn create_folder(&self, tenant_id: Uuid, draft: &FolderDraft) -> Result<Folder> {
        let folder = Folder {
            id: Uuid::new_v4(),
            tenant_id,
            name: draft.name.clone(),
            bookmark_count: 0,
            share_token: None,
            created_at: Utc::now(),
        };
        lock(&self.folders).push(folder.clone());
        Ok(folder)
    }

    async fn list_folders(&self, tenant_id: Uuid) -> Result<Vec<Folder>> {
        let mut folders = self.find_live(|row| row.tenant_id == tenant_id);
        folders.sort_by_key(|row| Reverse(row.created_at));
        Ok(folders)
    }

    async fn find_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        Ok(self
            .find_live(|row| row.tenant_id == tenant_id && row.id == id)
            .pop())
    }

    async fn find_last_folder(&self, tenant_id: Uuid) -> Result<Option<Folder>> {
        let folders = self.list_folders(tenant_id).await?;
        let last = lock(&self.bookmarks)
            .iter()
            .filter(|row| folders.iter().any(|folder| folder.id == row.folder_id))
            .max_by_key(|row| row.created_at)
            .map(|row| row.folder_id);
        let found = folders.iter().find(|folder| Some(folder.id) == last);
        Ok(found.or_else(|| folders.first()).cloned())
    }

    async fn delete_folder(&self, folder: &Folder) -> Result<()> {
        lock(&self.deleted).insert(folder.id, Utc::now());
        Ok(())
    }

    async fn restore_folder(&self, tenant_id: Uuid, id: Uuid) -> Result<Option<Folder>> {
        lock(&self.deleted).remove(&id);
        self.find_folder(tenant_id, id).await
    }

    async fn save_share_token(&self, folder: &Folder, token: Option<&str>) -> Result<()> {
        for row in lock(&self.folders).iter_mut() {
            if row.id == folder.id {
                row.share_token = token.map(str::to_string);
            }
        }
        Ok(())
    }

    async fn find_shared_folder(&self, token: &str) -> Result<Option<Folder>> {
        Ok(self
            .find_live(|row| row.share_token.as_deref() == Some(token))
            .pop())
    }
}
