use std::collections::HashMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::lock;
use crate::domain::plan_ask::{AskMail, PlanAsk, PlanAskRepository};
use crate::domain::port::Result;

#[derive(Default)]
pub struct MemoryAskRepository {
    asks: Mutex<Vec<PlanAsk>>,
    mails: Mutex<HashMap<Uuid, AskMail>>,
}

#[async_trait]
impl PlanAskRepository for MemoryAskRepository {
    async fn save_ask(&self, ask: &PlanAsk) -> Result<()> {
        let mut asks = lock(&self.asks);
        let owner = (ask.workspace_id, ask.person_id);
        asks.retain(|old| (old.workspace_id, old.person_id) != owner);
        asks.push(ask.clone());
        Ok(())
    }

    async fn find_ask(&self, workspace_id: Uuid, person_id: Uuid) -> Result<Option<PlanAsk>> {
        let asks = lock(&self.asks);
        let mut rows = asks.iter();
        let found = rows.find(|ask| (ask.workspace_id, ask.person_id) == (workspace_id, person_id));
        Ok(found.cloned())
    }

    async fn find_last_idea(&self, workspace_id: Uuid) -> Result<Option<PlanAsk>> {
        let asks = lock(&self.asks);
        let own = asks.iter().filter(|ask| ask.workspace_id == workspace_id);
        let open = own.filter(|ask| ask.is_open && ask.idea.is_some());
        Ok(open.max_by_key(|ask| ask.asked_at).cloned())
    }

    async fn list_open_asks(&self, since: DateTime<Utc>) -> Result<Vec<PlanAsk>> {
        let asks = lock(&self.asks);
        let open = asks
            .iter()
            .filter(|ask| ask.is_open && ask.asked_at > since);
        Ok(open.cloned().collect())
    }

    async fn try_close_ask(&self, ask: &PlanAsk) -> Result<bool> {
        let mut asks = lock(&self.asks);
        let found = asks.iter_mut().find(|old| old.is_open && *old == ask);
        let Some(found) = found else {
            return Ok(false);
        };
        found.is_open = false;
        Ok(true)
    }

    async fn try_take_mail(&self, workspace_id: Uuid, mail: &AskMail) -> Result<bool> {
        let mut mails = lock(&self.mails);
        if mails
            .get(&workspace_id)
            .is_some_and(|old| old.day == mail.day)
        {
            return Ok(false);
        }
        mails.insert(workspace_id, mail.clone());
        Ok(true)
    }

    async fn find_mail(&self, workspace_id: Uuid) -> Result<Option<AskMail>> {
        Ok(lock(&self.mails).get(&workspace_id).cloned())
    }

    async fn delete_mail(&self, workspace_id: Uuid) -> Result<()> {
        lock(&self.mails).remove(&workspace_id);
        Ok(())
    }
}
