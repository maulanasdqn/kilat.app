use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::old_account::{MoveNumbers, WaitingWork};
use super::port::Result;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveSheet {
    pub before: MoveNumbers,
    pub after: Option<MoveNumbers>,
    #[serde(default)]
    pub waiting: WaitingWork,
    #[serde(default)]
    pub seen_by: Vec<Uuid>,
}

#[async_trait]
pub trait MoveSheetRepository: Send + Sync {
    async fn find_sheet(&self, workspace_id: Uuid) -> Result<Option<MoveSheet>>;
    async fn save_seen(&self, workspace_id: Uuid, person_id: Uuid) -> Result<()>;
}

impl MoveSheet {
    pub fn is_new(&self, person_id: Uuid) -> bool {
        self.after.is_some() && !self.seen_by.contains(&person_id)
    }
}
