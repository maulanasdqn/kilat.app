use async_trait::async_trait;
use serde_json::json;

use super::retry::run_with_retries;
use super::SurrealAccountRepository;
use crate::domain::launch::{LaunchRepository, LaunchSource, LaunchTurn, LaunchVisitor};
use crate::domain::port::Result;

const SAVE_VISITOR: &str = "RETURN {
    LET $row = type::record('launch_visitors', $visitor.email);
    DELETE launch_visitors WHERE key = $visitor.key AND id != $row;
    IF !(SELECT VALUE id FROM $row)[0] {
        CREATE $row CONTENT { email: $visitor.email, key: $visitor.key,
            source: $visitor.source, language: $visitor.language, tries: 0,
            created_at: <datetime>$visitor.created_at } RETURN NONE;
    };
}";
const LIST_SOURCES: &str = "SELECT source, count() AS count FROM launch_visitors GROUP BY source";
const TAKE_EMAILS: &str = "RETURN {
    DELETE launch_visitors WHERE tries >= $max_tries AND taken_at <= <datetime>$retry_before;
    DELETE launch_visitors WHERE email IN (SELECT VALUE email FROM people);
    LET $rows = (SELECT id, email, created_at FROM launch_visitors
        WHERE !taken_at OR taken_at <= <datetime>$retry_before
        ORDER BY created_at LIMIT $size);
    FOR $row IN $rows {
        UPDATE $row.id SET taken_at = <datetime>$now, tries += 1 RETURN NONE;
    };
    RETURN $rows.map(|$row: any| $row.email);
}";
const DELETE_VISITOR: &str = "DELETE type::record('launch_visitors', $email)";

#[async_trait]
impl LaunchRepository for SurrealAccountRepository {
    async fn save_launch_visitor(&self, visitor: &LaunchVisitor) -> Result<()> {
        let vars = json!({ "visitor": visitor });
        run_with_retries(|| self.store.run(SAVE_VISITOR, vars.clone())).await
    }

    async fn list_launch_sources(&self) -> Result<Vec<LaunchSource>> {
        let mut rows: Vec<LaunchSource> = self.store.load_rows(LIST_SOURCES, json!({})).await?;
        rows.sort_by(|one, two| (two.count, &one.source).cmp(&(one.count, &two.source)));
        Ok(rows)
    }

    async fn take_launch_emails(&self, turn: LaunchTurn) -> Result<Vec<String>> {
        let vars = json!({
            "now": turn.now,
            "retry_before": turn.retry_before,
            "max_tries": turn.max_tries,
            "size": turn.size,
        });
        self.store.load_rows(TAKE_EMAILS, vars).await
    }

    async fn delete_launch_visitor(&self, email: &str) -> Result<()> {
        let vars = json!({ "email": email });
        self.store.run(DELETE_VISITOR, vars).await
    }
}
