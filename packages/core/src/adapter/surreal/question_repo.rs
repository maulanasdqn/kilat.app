use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::buyer_question::{BuyerQuestion, LookState, QuestionLook, QuestionTopic};
use crate::domain::port::Result;
use crate::domain::question_port::QuestionRepository;

const LOOK_FIELDS: &str = "word, country, state, started_at";
const QUESTION_FIELDS: &str = "*, record::id(id) AS id";
const START_LOOK: &str = "RETURN {
    LET $row = type::record('question_looks', [$topic.word, $topic.country]);
    LET $old = (SELECT VALUE started_at FROM ONLY $row);
    LET $known = IF $seen THEN <datetime>$seen END;
    IF $old IS NOT $known { RETURN 0; };
    UPSERT $row SET word = $topic.word, country = $topic.country, state = 'running',
        started_at = <datetime>$now;
    RETURN 1;
}";
const SAVE_LOOK: &str = "UPDATE type::record('question_looks', [$topic.word, $topic.country]) \
    SET state = $state RETURN NONE";
const SAVE_QUESTIONS: &str = "FOR $one IN $questions {
    UPSERT type::record('buyer_questions', <uuid>$one.id) SET word = $one.word,
        country = $one.country, text = $one.text, places = $one.places, answer = $one.answer,
        seen_at = <datetime>$one.seen_at;
};";

pub struct SurrealQuestionRepository {
    store: SurrealStore,
}

impl SurrealQuestionRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }
}

#[async_trait]
impl QuestionRepository for SurrealQuestionRepository {
    async fn try_start_look(&self, topic: &QuestionTopic, now: DateTime<Utc>) -> Result<bool> {
        let old = self.list_looks(std::slice::from_ref(topic)).await?.pop();
        if old.as_ref().is_some_and(|look| !look.is_due(now)) {
            return Ok(false);
        }
        let seen = old.map(|look| look.started_at);
        let vars = json!({ "topic": topic, "seen": seen, "now": now });
        Ok(self.store.load_count(START_LOOK, vars).await? == 1)
    }

    async fn save_look(&self, topic: &QuestionTopic, state: LookState) -> Result<()> {
        let vars = json!({ "topic": topic, "state": state });
        self.store.run(SAVE_LOOK, vars).await
    }

    async fn list_looks(&self, topics: &[QuestionTopic]) -> Result<Vec<QuestionLook>> {
        if topics.is_empty() {
            return Ok(Vec::new());
        }
        let query = format!(
            "SELECT {LOOK_FIELDS} FROM $topics.map(|$topic: any| \
            type::record('question_looks', [$topic.word, $topic.country]))"
        );
        let vars = json!({ "topics": topics });
        self.store.load_rows(&query, vars).await
    }

    async fn save_questions(&self, questions: &[BuyerQuestion]) -> Result<()> {
        let vars = json!({ "questions": questions });
        self.store.run(SAVE_QUESTIONS, vars).await
    }

    async fn list_questions(&self, topics: &[QuestionTopic]) -> Result<Vec<BuyerQuestion>> {
        let query = format!(
            "SELECT {QUESTION_FIELDS} FROM buyer_questions \
            WHERE {{ word: word, country: country }} IN $topics"
        );
        let vars = json!({ "topics": topics });
        self.store.load_rows(&query, vars).await
    }

    async fn find_question(&self, id: Uuid) -> Result<Option<BuyerQuestion>> {
        let query =
            format!("SELECT {QUESTION_FIELDS} FROM type::record('buyer_questions', <uuid>$id)");
        self.store.find_row(&query, json!({ "id": id })).await
    }

    async fn delete_old_questions(&self, before: DateTime<Utc>) -> Result<()> {
        let query = "DELETE buyer_questions WHERE seen_at < <datetime>$before RETURN NONE";
        self.store.run(query, json!({ "before": before })).await
    }
}
