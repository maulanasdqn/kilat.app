use async_trait::async_trait;
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::json;
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::adapter::surreal::retry::run_with_retries;
use crate::adapter::surreal::ROW_FIELDS;
use crate::domain::card_news::{CardNews, CardNewsRepository};
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;

const SAVE_NEWS: &str = "UPSERT type::record('card_news', \
    [$news.person_id, $news.card_id, $news.kind]) CONTENT object::extend($news, \
    { created_at: <datetime>$news.created_at }) RETURN NONE";
const LIST_NEWS: &str = "SELECT * OMIT id FROM card_news WHERE person_id = $person_id \
    ORDER BY created_at DESC LIMIT 50";
const DELETE_CARD_NEWS: &str = "DELETE card_news WHERE card_id = $card_id \
    AND (!$person_id OR person_id = $person_id) RETURN NONE";
const DELETE_NOTE_NEWS: &str = "DELETE card_news WHERE note_id = $note_id RETURN NONE";
const LIST_UNSENT: &str = "SELECT * OMIT id FROM card_news WHERE kind = 'given' \
    AND !mailed_at AND created_at > <datetime>$since ORDER BY created_at";
const TAKE_UNSENT: &str = "RETURN {
    LET $rows = (SELECT * FROM card_news WHERE person_id = $person_id AND kind = 'given'
        AND !mailed_at AND created_at > <datetime>$since ORDER BY created_at);
    UPDATE $rows.map(|$row| $row.id) SET mailed_at = time::now() RETURN NONE;
    RETURN $rows.map(|$row| object::remove($row, 'id'));
}";

#[async_trait]
impl CardNewsRepository for SurrealFolderRepository {
    async fn save_news(&self, news: &CardNews) -> Result<()> {
        self.store.run(SAVE_NEWS, json!({ "news": news })).await
    }

    async fn list_news(&self, person_id: Uuid) -> Result<Vec<CardNews>> {
        let vars = json!({ "person_id": person_id });
        self.store.load_rows(LIST_NEWS, vars).await
    }

    async fn delete_card_news(&self, card_id: Uuid, person_id: Option<Uuid>) -> Result<()> {
        let vars = json!({ "card_id": card_id, "person_id": person_id });
        self.store.run(DELETE_CARD_NEWS, vars).await
    }

    async fn delete_note_news(&self, note_id: Uuid) -> Result<()> {
        let vars = json!({ "note_id": note_id });
        self.store.run(DELETE_NOTE_NEWS, vars).await
    }

    async fn list_unsent_news(&self, since: DateTime<Utc>) -> Result<Vec<CardNews>> {
        let vars = json!({ "since": since });
        self.store.load_rows(LIST_UNSENT, vars).await
    }

    async fn take_unsent_news(
        &self,
        person_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<CardNews>> {
        let vars = json!({ "person_id": person_id, "since": since });
        run_with_retries(|| self.store.load_rows(TAKE_UNSENT, vars.clone())).await
    }

    async fn list_due_cards(
        &self,
        workspace_id: Uuid,
        today: NaiveDate,
    ) -> Result<Vec<ProjectCard>> {
        let query = format!(
            "SELECT {ROW_FIELDS}, '' AS text FROM project_cards \
             WHERE project_id IN (SELECT VALUE <string>record::id(id) FROM projects \
                 WHERE account_id = fn::find_account($workspace_id) AND !archived_at) \
             AND day AND day <= $today ORDER BY day, number"
        );
        let vars = json!({ "workspace_id": workspace_id, "today": today });
        self.store.load_rows(&query, vars).await
    }
}
