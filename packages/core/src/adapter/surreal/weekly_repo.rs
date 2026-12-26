use async_trait::async_trait;
use chrono::NaiveDate;
use serde_json::{json, Value};
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::SurrealPostRepository;
use crate::domain::port::Result;
use crate::domain::weekly_posts::{build_next_turn, WeeklyEnd, WeeklyPosts, WeeklyRepository};

const FIND_WEEKLY: &str = "SELECT * OMIT id FROM type::record('weekly_posts', <string>$id)";
const SAVE_WEEKLY: &str = "UPSERT type::record('weekly_posts', <string>$weekly.workspace_id) \
    CONTENT $weekly RETURN NONE";
const STOP_WEEKLY: &str = "UPDATE type::record('weekly_posts', <string>$id) \
    SET is_on = false RETURN NONE";
const LIST_WEEKLY: &str = "SELECT * OMIT id FROM weekly_posts WHERE is_on = true \
    AND !fn::is_closed(workspace_id)";
const TAKE_MONDAY: &str = "RETURN { \
    LET $row = type::record('weekly_posts', <string>$id); \
    LET $old = (SELECT is_on, next_monday FROM ONLY $row); \
    IF !$old.is_on OR $old.next_monday > $monday { RETURN false; }; \
    UPDATE $row SET next_monday = $next RETURN NONE; \
    RETURN true; }";
const RESTORE_MONDAY: &str = "UPDATE type::record('weekly_posts', <string>$id) \
    SET next_monday = $monday RETURN NONE";
const SAVE_END: &str = "UPDATE type::record('weekly_posts', <string>$id) \
    SET last = $end RETURN NONE";

#[async_trait]
impl WeeklyRepository for SurrealPostRepository {
    async fn find_weekly(&self, workspace_id: Uuid) -> Result<Option<WeeklyPosts>> {
        let vars = json!({ "id": workspace_id });
        self.store.find_row(FIND_WEEKLY, vars).await
    }

    async fn save_weekly(&self, weekly: &WeeklyPosts) -> Result<()> {
        let vars = json!({ "weekly": weekly });
        try_conflict_again(|| self.store.run(SAVE_WEEKLY, vars.clone())).await
    }

    async fn stop_weekly(&self, workspace_id: Uuid) -> Result<()> {
        let vars = json!({ "id": workspace_id });
        try_conflict_again(|| self.store.run(STOP_WEEKLY, vars.clone())).await
    }

    async fn list_weekly(&self) -> Result<Vec<WeeklyPosts>> {
        self.store.load_rows(LIST_WEEKLY, json!({})).await
    }

    async fn take_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<bool> {
        let next = build_next_turn(monday);
        let vars = json!({ "id": workspace_id, "monday": monday, "next": next });
        let load = || self.store.load_value(TAKE_MONDAY, vars.clone());
        Ok(try_conflict_again(load).await? == Value::Bool(true))
    }

    async fn restore_monday(&self, workspace_id: Uuid, monday: NaiveDate) -> Result<()> {
        let vars = json!({ "id": workspace_id, "monday": monday });
        try_conflict_again(|| self.store.run(RESTORE_MONDAY, vars.clone())).await
    }

    async fn save_weekly_end(&self, workspace_id: Uuid, end: WeeklyEnd) -> Result<()> {
        let vars = json!({ "id": workspace_id, "end": end });
        try_conflict_again(|| self.store.run(SAVE_END, vars.clone())).await
    }
}
