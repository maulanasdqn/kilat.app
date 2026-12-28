use std::cmp::Reverse;

use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::card_news::{CardNews, CardNewsRepository, NewsKind};
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;

#[derive(Debug, Clone)]
pub(super) struct SavedNews {
    news: CardNews,
    is_mailed: bool,
}

impl SavedNews {
    pub(super) fn is_of_card(&self, card_id: Uuid) -> bool {
        self.news.card_id == card_id
    }

    fn is_unsent(&self, since: DateTime<Utc>) -> bool {
        self.news.kind == NewsKind::Given && !self.is_mailed && self.news.created_at > since
    }

    fn has_key(&self, news: &CardNews) -> bool {
        let own = &self.news;
        let is_same = own.card_id == news.card_id && own.kind == news.kind;
        is_same && own.person_id == news.person_id
    }
}

impl MemoryFolderRepository {
    fn list_project_ids(&self, workspace_id: Uuid) -> Vec<Uuid> {
        let projects = lock(&self.projects);
        let own = projects.iter().filter(|row| row.is_open_in(workspace_id));
        own.map(|row| row.project.id).collect()
    }
}

#[async_trait]
impl CardNewsRepository for MemoryFolderRepository {
    async fn save_news(&self, news: &CardNews) -> Result<()> {
        let mut rows = lock(&self.news);
        rows.retain(|row| !row.has_key(news));
        rows.push(SavedNews {
            news: news.clone(),
            is_mailed: false,
        });
        Ok(())
    }

    async fn list_news(&self, person_id: Uuid) -> Result<Vec<CardNews>> {
        let rows = lock(&self.news);
        let own = rows.iter().filter(|row| row.news.person_id == person_id);
        let mut own: Vec<CardNews> = own.map(|row| row.news.clone()).collect();
        own.sort_by_key(|news| Reverse(news.created_at));
        Ok(own)
    }

    async fn delete_card_news(&self, card_id: Uuid, person_id: Option<Uuid>) -> Result<()> {
        let is_other = |news: &CardNews| person_id.is_some_and(|id| id != news.person_id);
        lock(&self.news).retain(|row| row.news.card_id != card_id || is_other(&row.news));
        Ok(())
    }

    async fn delete_note_news(&self, note_id: Uuid) -> Result<()> {
        lock(&self.news).retain(|row| row.news.note_id != Some(note_id));
        Ok(())
    }

    async fn list_unsent_news(&self, since: DateTime<Utc>) -> Result<Vec<CardNews>> {
        let rows = lock(&self.news);
        let open = rows.iter().filter(|row| row.is_unsent(since));
        Ok(open.map(|row| row.news.clone()).collect())
    }

    async fn take_unsent_news(
        &self,
        person_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<CardNews>> {
        let mut rows = lock(&self.news);
        let own = rows
            .iter_mut()
            .filter(|row| row.news.person_id == person_id);
        let open = own.filter(|row| row.is_unsent(since)).map(|row| {
            row.is_mailed = true;
            row.news.clone()
        });
        Ok(open.collect())
    }

    async fn list_due_cards(
        &self,
        workspace_id: Uuid,
        today: NaiveDate,
    ) -> Result<Vec<ProjectCard>> {
        let project_ids = self.list_project_ids(workspace_id);
        let cards = lock(&self.cards);
        let is_due = |card: &&ProjectCard| card.fields.day.is_some_and(|day| day <= today);
        let own = cards.iter().filter(is_due);
        let own = own.filter(|card| project_ids.contains(&card.project_id));
        let mut own: Vec<ProjectCard> = own.cloned().collect();
        own.sort_by_key(|card| (card.fields.day, card.number));
        Ok(own)
    }
}
