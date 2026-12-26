use async_trait::async_trait;
use uuid::Uuid;

use super::folder_repo::MemoryFolderRepository;
use super::lock;
use crate::domain::added_ad::{AddedAd, AddedAdRepository, AddedMark, AddedPlace};
use crate::domain::port::Result;

impl MemoryFolderRepository {
    fn list_places(&self, ad_id: Uuid) -> Vec<AddedPlace> {
        let deleted = lock(&self.deleted);
        let rows = lock(&self.bookmarks);
        let places = rows.iter().filter(|row| row.details.target_id == ad_id);
        let removed = places.map(|row| deleted.get(&row.id).or(deleted.get(&row.folder_id)));
        let removed = removed.map(|day| AddedPlace {
            removed_at: day.copied(),
        });
        removed.collect()
    }
}

#[async_trait]
impl AddedAdRepository for MemoryFolderRepository {
    async fn save_added(&self, ad: &AddedAd) -> Result<()> {
        let mut rows = lock(&self.added);
        rows.retain(|row| row.id != ad.id);
        rows.push(ad.clone());
        Ok(())
    }

    async fn find_added(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<AddedAd>> {
        let rows = lock(&self.added);
        let found = rows
            .iter()
            .find(|row| row.id == id && row.workspace_id == workspace_id);
        Ok(found.cloned())
    }

    async fn list_marks(&self) -> Result<Vec<AddedMark>> {
        let rows = lock(&self.added).clone();
        let marks = rows.into_iter().map(|row| AddedMark {
            places: self.list_places(row.id),
            id: row.id,
            image_key: row.image_key,
            updated_at: row.updated_at,
        });
        Ok(marks.collect())
    }

    async fn delete_added(&self, id: Uuid) -> Result<()> {
        lock(&self.added).retain(|row| row.id != id);
        lock(&self.bookmarks).retain(|row| row.details.target_id != id);
        Ok(())
    }
}
