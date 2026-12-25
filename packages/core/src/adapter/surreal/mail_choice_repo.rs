use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::json;
use uuid::Uuid;

use super::retry::try_conflict_again;
use super::{SurrealAccountRepository, ROW_FIELDS};
use crate::domain::account::Person;
use crate::domain::error::DomainError;
use crate::domain::mail_choice::{
    DailyReader, DailyTurn, MailChoiceRepository, MailKind, WeekTurn,
};
use crate::domain::port::Result;

const SAVE_KEY: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.key = mails.key ?? $key RETURN VALUE mails.key";
const STOP_KIND: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.stopped = array::union(mails.stopped ?? [], [$kind]) RETURN NONE";
const START_KIND: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.stopped = array::complement(mails.stopped ?? [], [$kind]) RETURN NONE";
const LIST_READERS: &str = "SELECT *, record::id(id) AS id, \
    (SELECT tenant_id, created_at FROM memberships \
        WHERE person_id = <string>record::id($parent.id) AND !removed_at \
            AND !fn::is_closed(tenant_id) \
        ORDER BY created_at).tenant_id AS workspace_ids \
    FROM people WHERE confirmed_at AND !left_at AND !is_unopened AND $kind NOT IN (mails.stopped ?? [])";
const DAILY_OPEN: &str = "AND (!mails.daily_at OR mails.daily_at < <datetime>$since)";
const TAKE_WEEK: &str = "RETURN {
    LET $row = type::record('week_mails', [$turn.person_id, $turn.workspace_id]);
    LET $old = (SELECT week, keys FROM ONLY $row);
    IF $old.week = $turn.monday { RETURN []; };
    UPSERT $row SET week = $turn.monday RETURN NONE;
    RETURN [$old.keys ?? []];
}";
const RESTORE_WEEK: &str = "UPDATE type::record('week_mails', \
    [$turn.person_id, $turn.workspace_id]) SET week = NONE WHERE week = $turn.monday RETURN NONE";
const SAVE_KEYS: &str = "UPDATE type::record('week_mails', [$turn.person_id, $turn.workspace_id]) \
    SET keys = $keys RETURN NONE";
const TAKE_DAILY: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.daily_at = <datetime>$now \
    WHERE !mails.daily_at OR mails.daily_at < <datetime>$since RETURN VALUE record::id(id)";
const SAVE_POSTS: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.daily_posts = $posts RETURN NONE";
const SAVE_MAILED: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.mailed_at = <datetime>$mailed_at RETURN NONE";
const SAVE_LATE: &str = "UPDATE type::record('people', <uuid>$id) SET \
    mails.late_posts = $posts RETURN NONE";

#[async_trait]
impl MailChoiceRepository for SurrealAccountRepository {
    async fn find_mail_person(&self, person_id: Uuid) -> Result<Option<Person>> {
        let query = format!("SELECT {ROW_FIELDS} FROM type::record('people', <uuid>$id)");
        self.store
            .find_row(&query, json!({ "id": person_id }))
            .await
    }

    async fn list_owners(&self, workspace_id: Uuid) -> Result<Vec<Person>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM (SELECT VALUE type::record('people', <uuid>person_id) \
             FROM memberships WHERE tenant_id = $workspace_id AND role != 'editor') WHERE !left_at"
        );
        let vars = json!({ "workspace_id": workspace_id });
        self.store.load_rows(&query, vars).await
    }

    async fn find_key_person(&self, key: &str) -> Result<Option<Person>> {
        let query = format!("SELECT {ROW_FIELDS} FROM people WHERE mails.key = $key LIMIT 1");
        self.store.find_row(&query, json!({ "key": key })).await
    }

    async fn save_mail_key(&self, person_id: Uuid, key: &str) -> Result<String> {
        let vars = json!({ "id": person_id, "key": key });
        let saved: Vec<String> = self.store.load_rows(SAVE_KEY, vars).await?;
        let saved = saved.into_iter().next();
        saved.ok_or_else(|| DomainError::NotFound(format!("person {person_id}")))
    }

    async fn save_mail_choice(
        &self,
        person_id: Uuid,
        (kind, is_on): (MailKind, bool),
    ) -> Result<()> {
        let query = if is_on { START_KIND } else { STOP_KIND };
        let vars = json!({ "id": person_id, "kind": kind });
        self.store.run(query, vars).await
    }

    async fn list_daily_readers(&self, since: DateTime<Utc>) -> Result<Vec<DailyReader>> {
        let vars = json!({ "since": since, "kind": MailKind::Daily });
        let query = format!("{LIST_READERS} {DAILY_OPEN}");
        self.store.load_rows(&query, vars).await
    }

    async fn take_daily_turn(&self, person_id: Uuid, turn: DailyTurn) -> Result<bool> {
        let vars = json!({ "id": person_id, "now": turn.now, "since": turn.since });
        let taken: Vec<Uuid> = self.store.load_rows(TAKE_DAILY, vars).await?;
        Ok(!taken.is_empty())
    }

    async fn save_daily_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()> {
        let vars = json!({ "id": person_id, "posts": posts });
        self.store.run(SAVE_POSTS, vars).await
    }

    async fn save_post_mail(&self, person_id: Uuid, mailed_at: DateTime<Utc>) -> Result<()> {
        let vars = json!({ "id": person_id, "mailed_at": mailed_at });
        self.store.run(SAVE_MAILED, vars).await
    }

    async fn save_late_posts(&self, person_id: Uuid, posts: &[String]) -> Result<()> {
        let vars = json!({ "id": person_id, "posts": posts });
        self.store.run(SAVE_LATE, vars).await
    }

    async fn list_weekly_readers(&self) -> Result<Vec<DailyReader>> {
        let vars = json!({ "kind": MailKind::Weekly });
        self.store.load_rows(LIST_READERS, vars).await
    }

    async fn take_week_turn(&self, turn: WeekTurn) -> Result<Option<Vec<String>>> {
        let vars = json!({ "turn": turn });
        let taken: Vec<Vec<String>> =
            try_conflict_again(|| self.store.load_rows(TAKE_WEEK, vars.clone())).await?;
        Ok(taken.into_iter().next())
    }

    async fn restore_week_turn(&self, turn: WeekTurn) -> Result<()> {
        self.store.run(RESTORE_WEEK, json!({ "turn": turn })).await
    }

    async fn save_week_keys(&self, turn: WeekTurn, keys: &[String]) -> Result<()> {
        let vars = json!({ "turn": turn, "keys": keys });
        self.store.run(SAVE_KEYS, vars).await
    }
}
