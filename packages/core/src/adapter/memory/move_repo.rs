use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use uuid::Uuid;

use super::lock;
use crate::domain::move_sheet::{MoveSheet, MoveSheetRepository};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryMoveRepository {
    sheets: Mutex<HashMap<Uuid, MoveSheet>>,
}

impl MemoryMoveRepository {
    pub fn save_sheet(&self, workspace_id: Uuid, sheet: MoveSheet) {
        lock(&self.sheets).insert(workspace_id, sheet);
    }
}

#[async_trait]
impl MoveSheetRepository for MemoryMoveRepository {
    async fn find_sheet(&self, workspace_id: Uuid) -> Result<Option<MoveSheet>> {
        Ok(lock(&self.sheets).get(&workspace_id).cloned())
    }

    async fn save_seen(&self, workspace_id: Uuid, person_id: Uuid) -> Result<()> {
        if let Some(sheet) = lock(&self.sheets).get_mut(&workspace_id) {
            sheet.seen_by.push(person_id);
        }
        Ok(())
    }
}
