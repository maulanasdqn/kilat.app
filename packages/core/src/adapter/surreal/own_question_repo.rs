use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::own_question::{OwnQuestionRepository, OwnTopic, MOST_OWN_TOPICS};
use crate::domain::port::Result;
use crate::domain::source_search::build_search_word;

const SAVE_TOPIC: &str = "UPSERT type::record('own_topics', [$workspace, $topic.word, \
    $topic.country]) SET workspace_id = $workspace, text = $topic.text, word = $topic.word, \
    country = $topic.country, asked_at = time::now() RETURN NONE";
const HIDE_TEXT: &str = "UPSERT type::record('hidden_questions', [$workspace, $word]) \
    SET workspace_id = $workspace, word = $word RETURN NONE";
const SHOW_TEXT: &str = "DELETE type::record('hidden_questions', [$workspace, $word]) RETURN NONE";

#[derive(Deserialize)]
struct HiddenRow {
    word: String,
}

pub struct SurrealOwnQuestionRepository {
    store: SurrealStore,
}

impl SurrealOwnQuestionRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl OwnQuestionRepository for SurrealOwnQuestionRepository {
    async fn save_topic(&self, workspace_id: Uuid, topic: &OwnTopic) -> Result<()> {
        let vars = json!({ "workspace": workspace_id, "topic": topic });
        self.store.run(SAVE_TOPIC, vars).await
    }

    async fn list_topics(&self, workspace_id: Uuid) -> Result<Vec<OwnTopic>> {
        let query = format!(
            "SELECT text, word, country, asked_at FROM own_topics WHERE workspace_id = $workspace \
            ORDER BY asked_at DESC LIMIT {MOST_OWN_TOPICS}"
        );
        let vars = json!({ "workspace": workspace_id });
        self.store.load_rows(&query, vars).await
    }

    async fn delete_old_topics(&self, before: DateTime<Utc>) -> Result<()> {
        let query = "DELETE own_topics WHERE asked_at < <datetime>$before RETURN NONE";
        self.store.run(query, json!({ "before": before })).await
    }

    async fn hide_text(&self, workspace_id: Uuid, text: &str) -> Result<()> {
        let vars = json!({ "workspace": workspace_id, "word": build_search_word(text) });
        self.store.run(HIDE_TEXT, vars).await
    }

    async fn show_text(&self, workspace_id: Uuid, text: &str) -> Result<()> {
        let vars = json!({ "workspace": workspace_id, "word": build_search_word(text) });
        self.store.run(SHOW_TEXT, vars).await
    }

    async fn list_hidden(&self, workspace_id: Uuid) -> Result<Vec<String>> {
        let query = "SELECT word FROM hidden_questions WHERE workspace_id = $workspace";
        let vars = json!({ "workspace": workspace_id });
        let rows: Vec<HiddenRow> = self.store.load_rows(query, vars).await?;
        Ok(rows.into_iter().map(|row| row.word).collect())
    }
}
