use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use super::super::retry::run_with_retries;
use super::super::SurrealAccountRepository;
use crate::domain::discord::{
    DiscordRepository, DiscordRequest, DiscordStart, OldRequests, RequestEnd, MOST_REQUESTS,
    REQUEST_DAYS,
};
use crate::domain::port::Result;

const FIELDS: &str = "record::id(id) AS id, text, link, server, channel, written_at, saved_at, \
    answered_at";
const SAVE_START: &str = "{ \
    DELETE discord_starts WHERE person_id = $start.person_id; \
    CREATE type::record('discord_starts', $start.key) SET person_id = $start.person_id, \
        project_id = $start.project_id, started_at = <datetime>$start.started_at RETURN NONE; \
    }";
const TAKE_START: &str = "SELECT record::id(id) AS key, person_id, project_id, started_at \
    FROM (DELETE type::record('discord_starts', $key) RETURN BEFORE)";
const SAVE_USER: &str = "{ \
    LET $row = type::record('discord_users', $user); \
    LET $old = (SELECT VALUE person_id FROM $row)[0]; \
    IF $old AND $old != $person { DELETE discord_requests WHERE person_id = $old; }; \
    DELETE discord_users WHERE person_id = $person AND id != $row; \
    UPSERT $row SET person_id = $person, saved_at = time::now() RETURN NONE; \
    }";
const DELETE_USER: &str = "{ \
    DELETE discord_starts WHERE person_id = $person; \
    DELETE discord_users WHERE person_id = $person; \
    DELETE discord_requests WHERE person_id = $person; \
    }";

#[derive(Deserialize)]
struct PersonRow {
    person_id: Uuid,
}

#[derive(Deserialize)]
struct StartRow {
    key: String,
    person_id: Uuid,
    project_id: Uuid,
    started_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct EndRow {
    end: String,
}

fn build_save_query() -> String {
    format!(
        "{{ \
        LET $row = type::record('discord_requests', $id); \
        LET $old = (SELECT saved_at, removed_at FROM $row)[0]; \
        IF $old AND !$old.removed_at AND $old.saved_at > time::now() - {REQUEST_DAYS}d {{ \
            RETURN {{ end: 'known' }}; }}; \
        LET $own = (SELECT VALUE id FROM discord_requests WHERE person_id = $person \
            AND !removed_at); \
        IF array::len($own) >= {MOST_REQUESTS} {{ RETURN {{ end: 'full' }}; }}; \
        UPSERT $row CONTENT {{ person_id: $person, text: $new.text, link: $new.link, \
            server: $new.server, channel: $new.channel, \
            written_at: <datetime>$new.written_at, saved_at: <datetime>$new.saved_at }} \
            RETURN NONE; \
        RETURN {{ end: 'saved' }}; \
        }}"
    )
}

fn build_shown_query(filter: &str) -> String {
    format!(
        "SELECT {FIELDS} FROM discord_requests WHERE person_id = $person AND !removed_at \
        AND saved_at > time::now() - {REQUEST_DAYS}d {filter} ORDER BY saved_at DESC"
    )
}

#[async_trait]
impl DiscordRepository for SurrealAccountRepository {
    async fn save_start(&self, start: &DiscordStart) -> Result<()> {
        self.store.run(SAVE_START, json!({ "start": start })).await
    }

    async fn take_start(&self, key: &str) -> Result<Option<DiscordStart>> {
        let row: Option<StartRow> = self
            .store
            .find_row(TAKE_START, json!({ "key": key }))
            .await?;
        Ok(row.map(|row| DiscordStart {
            key: row.key,
            person_id: row.person_id,
            project_id: row.project_id,
            started_at: row.started_at,
        }))
    }

    async fn save_user(&self, person_id: Uuid, user_id: &str) -> Result<()> {
        let vars = json!({ "person": person_id, "user": user_id });
        run_with_retries(|| self.store.run(SAVE_USER, vars.clone())).await
    }

    async fn find_person(&self, user_id: &str) -> Result<Option<Uuid>> {
        let query = "SELECT person_id FROM type::record('discord_users', $user)";
        let vars = json!({ "user": user_id });
        let row: Option<PersonRow> = self.store.find_row(query, vars).await?;
        Ok(row.map(|row| row.person_id))
    }

    async fn has_user(&self, person_id: Uuid) -> Result<bool> {
        let query = "SELECT person_id FROM discord_users WHERE person_id = $person LIMIT 1";
        let vars = json!({ "person": person_id });
        let row: Option<PersonRow> = self.store.find_row(query, vars).await?;
        Ok(row.is_some())
    }

    async fn delete_user(&self, person_id: Uuid) -> Result<()> {
        let vars = json!({ "person": person_id });
        run_with_retries(|| self.store.run(DELETE_USER, vars.clone())).await
    }

    async fn save_request(&self, person_id: Uuid, request: &DiscordRequest) -> Result<RequestEnd> {
        let vars = json!({ "person": person_id, "id": request.id, "new": request });
        let query = build_save_query();
        let save = || self.store.find_row::<EndRow>(&query, vars.clone());
        let row = run_with_retries(save).await?;
        Ok(match row.as_ref().map(|row| row.end.as_str()) {
            Some("known") => RequestEnd::Known,
            Some("full") => RequestEnd::Full,
            _ => RequestEnd::Saved,
        })
    }

    async fn list_requests(&self, person_id: Uuid) -> Result<Vec<DiscordRequest>> {
        let vars = json!({ "person": person_id });
        self.store.load_rows(&build_shown_query(""), vars).await
    }

    async fn find_request(&self, person_id: Uuid, id: Uuid) -> Result<Option<DiscordRequest>> {
        let query = build_shown_query("AND id = type::record('discord_requests', $id)");
        let vars = json!({ "person": person_id, "id": id });
        self.store.find_row(&query, vars).await
    }

    async fn set_answered(&self, person_id: Uuid, id: Uuid) -> Result<()> {
        let query = "UPDATE type::record('discord_requests', $id) \
            SET answered_at = answered_at ?? time::now() WHERE person_id = $person RETURN NONE";
        let vars = json!({ "person": person_id, "id": id });
        self.store.run(query, vars).await
    }

    async fn set_removed(&self, person_id: Uuid, id: Uuid, is_removed: bool) -> Result<()> {
        let query = "UPDATE type::record('discord_requests', $id) \
            SET removed_at = IF $is_removed { time::now() } ELSE { NONE } \
            WHERE person_id = $person RETURN NONE";
        let vars = json!({ "person": person_id, "id": id, "is_removed": is_removed });
        self.store.run(query, vars).await
    }

    async fn delete_old_requests(&self, old: OldRequests) -> Result<()> {
        let query = "DELETE discord_requests WHERE saved_at < <datetime>$saved \
            OR (removed_at AND removed_at < <datetime>$removed) RETURN NONE; \
            DELETE discord_starts WHERE started_at < time::now() - 1d RETURN NONE";
        let vars = json!({ "saved": old.saved_before, "removed": old.removed_before });
        self.store.run(query, vars).await
    }
}
