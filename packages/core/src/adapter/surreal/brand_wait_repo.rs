use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealAccountRepository;
use crate::domain::brand_wait::{BrandTurn, BrandWait, BrandWaitRepository};
use crate::domain::port::Result;

const LIST_TURNS: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $rows = (SELECT id, created_at, waits_from FROM tenants
        WHERE (id = type::record('tenants', <uuid>$account) OR account_id = $account)
        AND !removed_at ORDER BY created_at);
    RETURN $rows.map(|$row: any| {
        LET $id = <string>record::id($row.id);
        RETURN { id: $id, waits_from: $row.waits_from,
            posts: count((SELECT VALUE id FROM posts WHERE workspace_id = $id
                AND created_at >= <datetime>$since AND !is_deleted AND words.text)) };
    });
}";
const SAVE_WAITS: &str = "RETURN {
    FOR $wait IN $waits {
        LET $row = type::record('tenants', <uuid>$wait.id);
        LET $old = (SELECT VALUE waits_from FROM $row)[0];
        IF $old AND $old <= <datetime>$now AND !$wait.waits_from {
            UPDATE posts SET plan = NONE, due_at = NONE,
                delivery = IF delivery.draft_id { { tries: 0, draft_id: delivery.draft_id } }
                WHERE workspace_id = $wait.id AND !is_deleted AND due_at AND due_at <= <datetime>$now
                AND !delivery.problem
                AND (due_at > $old OR array::len(plan.auto_places ?? []) > 0) RETURN NONE;
        };
        UPDATE $row SET waits_from = IF $wait.waits_from { <datetime>$wait.waits_from }
            RETURN NONE;
    };
}";
const FIND_WAIT: &str = "SELECT VALUE waits_from FROM type::record('tenants', <uuid>$id) \
    WHERE waits_from";

#[async_trait]
impl BrandWaitRepository for SurrealAccountRepository {
    async fn list_brand_turns(
        &self,
        workspace_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<BrandTurn>> {
        let vars = json!({ "workspace_id": workspace_id, "since": since });
        self.store.load_rows(LIST_TURNS, vars).await
    }

    async fn save_brand_waits(&self, waits: &[BrandWait], now: DateTime<Utc>) -> Result<()> {
        let vars = json!({ "waits": waits, "now": now });
        try_conflict_again(|| self.store.run(SAVE_WAITS, vars.clone())).await
    }

    async fn find_brand_wait(&self, workspace_id: Uuid) -> Result<Option<DateTime<Utc>>> {
        let vars = json!({ "id": workspace_id });
        let found: Vec<DateTime<Utc>> = self.store.load_rows(FIND_WAIT, vars).await?;
        Ok(found.into_iter().next())
    }
}
