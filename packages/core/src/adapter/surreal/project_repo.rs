use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::adapter::surreal::retry::run_with_retries;
use crate::adapter::surreal::ROW_FIELDS;
use crate::domain::port::Result;
use crate::domain::project::Project;
use crate::domain::project_card::{CardChange, CardFields, CardMove, ProjectCard, MOST_CARDS};
use crate::domain::project_port::{CardSum, ProjectEnd, ProjectRepository, ProjectSum};

#[derive(Deserialize)]
struct ProjectRow {
    #[serde(flatten)]
    project: Project,
    cards: Vec<CardSum>,
}

const MOST_PROJECTS: i64 = 50;
const LIST_PROJECTS: &str = "SELECT *, record::id(id) AS id, \
    (SELECT status_id, value FROM project_cards \
        WHERE project_id = <string>record::id($parent.id)) AS cards \
    FROM projects WHERE account_id = fn::find_account($workspace_id) ORDER BY created_at DESC";
const CREATE_PROJECT: &str = "RETURN {
    LET $account = fn::find_account($workspace_id);
    LET $names = (SELECT VALUE short_name FROM projects WHERE account_id = $account);
    IF $project.short_name IN $names { RETURN ['known']; };
    IF array::len($names) >= $max { RETURN ['full']; };
    UPSERT type::record('project_turns', $account) SET turns = (turns ?? 0) + 1 RETURN NONE;
    CREATE type::record('projects', <uuid>$project.id) SET account_id = $account,
        name = $project.name, short_name = $project.short_name, template = $project.template,
        currency = $project.currency, statuses = $project.statuses, labels = $project.labels,
        version = $project.version, last_number = 0, created_at = time::now() RETURN NONE;
    RETURN ['saved'];
}";
const SAVE_PROJECT: &str = "RETURN {
    LET $row = type::record('projects', <uuid>$project.id);
    LET $old = (SELECT version, labels FROM ONLY $row);
    IF $old.version != $project.version { RETURN 0; };
    UPDATE $row SET name = $project.name, statuses = $project.statuses, labels = $project.labels,
        archived_at = IF $project.archived_at { <datetime>$project.archived_at },
        version += 1 RETURN NONE;
    LET $lost = array::complement($old.labels.map(|$one| $one.id),
        $project.labels.map(|$one| $one.id));
    IF array::len($lost) > 0 {
        UPDATE project_cards SET label_ids = array::complement(label_ids, $lost)
            WHERE project_id = $project.id AND label_ids ANYINSIDE $lost RETURN NONE;
    };
    RETURN 1;
}";
const DELETE_STATUS: &str = "RETURN {
    LET $row = type::record('projects', <uuid>$project.id);
    IF (SELECT VALUE version FROM ONLY $row) != $project.version { RETURN 0; };
    LET $cards = (SELECT id, place FROM project_cards
        WHERE project_id = $project.id AND status_id = $from ORDER BY place);
    IF array::len($cards) > 0 AND !$to { RETURN 0; };
    LET $next = ((SELECT VALUE place FROM project_cards
        WHERE project_id = $project.id AND status_id = $to ORDER BY place DESC LIMIT 1)[0] ?? 0) + 1;
    FOR $i IN 0..array::len($cards) {
        UPDATE $cards[$i].id SET status_id = $to, place = $next + $i,
            moved_at = time::now() RETURN NONE;
    };
    UPDATE $row SET statuses = $project.statuses, version += 1 RETURN NONE;
    RETURN 1;
}";
const CREATE_CARD: &str = "RETURN {
    LET $row = type::record('projects', <uuid>$project_id);
    LET $known = (SELECT VALUE statuses.id FROM ONLY $row) ?? [];
    LET $places = (SELECT VALUE place FROM project_cards WHERE project_id = $project_id
        AND status_id = $status_id ORDER BY place LIMIT 1);
    LET $count = (SELECT count() FROM project_cards WHERE project_id = $project_id GROUP ALL)[0];
    IF $status_id NOT IN $known OR ($count.count ?? 0) >= $max { RETURN []; };
    LET $number = (UPDATE ONLY $row SET last_number += 1 RETURN VALUE last_number);
    LET $card = type::record('project_cards', <uuid>$id);
    CREATE $card CONTENT $fields RETURN NONE;
    UPDATE $card SET project_id = $project_id, status_id = $status_id, number = $number,
        place = ($places[0] ?? 0) - 1, moved_at = time::now(), created_at = time::now() RETURN NONE;
    RETURN (SELECT *, record::id(id) AS id FROM $card);
}";
const SAVE_CARD: &str = "UPDATE type::record('project_cards', <uuid>$id) MERGE $fields \
    WHERE project_id RETURN NONE";
const DELETE_CARD: &str = "RETURN {
    LET $lost = (DELETE type::record('project_cards', <uuid>$id)
        WHERE project_id = $project_id RETURN BEFORE);
    IF array::len($lost) > 0 {
        DELETE card_events, card_news WHERE card_id = $id RETURN NONE;
    };
}";
const MOVE_CARD: &str = "RETURN {
    LET $card = type::record('project_cards', <uuid>$id);
    LET $row = type::record('projects', <uuid>$project_id);
    LET $known = (SELECT VALUE statuses.id FROM ONLY $row) ?? [];
    LET $old = (SELECT project_id, status_id FROM ONLY $card);
    IF $status_id NOT IN $known OR $old.project_id != $project_id { RETURN 0; };
    UPDATE $row SET turns = (turns ?? 0) + 1 RETURN NONE;
    LET $rest = (SELECT id, place FROM project_cards WHERE project_id = $project_id
        AND status_id = $status_id AND id != $card ORDER BY place).map(|$one| $one.id);
    LET $place = math::min([$place, array::len($rest)]);
    LET $rows = array::concat(array::slice($rest, 0, $place), [$card], array::slice($rest, $place));
    IF $old.status_id != $status_id {
        UPDATE $card SET status_id = $status_id, moved_at = time::now() RETURN NONE;
    };
    FOR $i IN 0..array::len($rows) { UPDATE $rows[$i] SET place = $i WHERE place != $i RETURN NONE; };
    RETURN 1;
}";

#[async_trait]
impl ProjectRepository for SurrealFolderRepository {
    async fn list_projects(&self, workspace_id: Uuid) -> Result<Vec<ProjectSum>> {
        let vars = json!({ "workspace_id": workspace_id });
        let rows: Vec<ProjectRow> = self.store.load_rows(LIST_PROJECTS, vars).await?;
        let rows = rows.into_iter();
        Ok(rows
            .map(|row| ProjectSum::build(row.project, &row.cards))
            .collect())
    }

    async fn find_project(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Project>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('projects', <uuid>$id) \
             WHERE account_id = fn::find_account($workspace_id)"
        );
        let vars = json!({ "id": id, "workspace_id": workspace_id });
        self.store.find_row(&query, vars).await
    }

    async fn create_project(&self, workspace_id: Uuid, project: &Project) -> Result<ProjectEnd> {
        let vars = json!({
            "workspace_id": workspace_id, "project": project, "max": MOST_PROJECTS
        });
        let run = || self.store.find_row(CREATE_PROJECT, vars.clone());
        let end = run_with_retries(run).await?;
        Ok(end.unwrap_or(ProjectEnd::Full))
    }

    async fn save_project(&self, project: &Project) -> Result<bool> {
        self.run_turn(SAVE_PROJECT, json!({ "project": project }))
            .await
    }

    async fn delete_status(
        &self,
        project: &Project,
        (from, to): (Uuid, Option<Uuid>),
    ) -> Result<bool> {
        let vars = json!({ "project": project, "from": from, "to": to });
        self.run_turn(DELETE_STATUS, vars).await
    }

    async fn list_cards(&self, project_id: Uuid) -> Result<Vec<ProjectCard>> {
        let query = format!(
            "SELECT {ROW_FIELDS}, '' AS text FROM project_cards WHERE project_id = $project_id \
             ORDER BY place, number DESC"
        );
        let vars = json!({ "project_id": project_id });
        self.store.load_rows(&query, vars).await
    }

    async fn find_card(&self, project_id: Uuid, id: Uuid) -> Result<Option<ProjectCard>> {
        let query = format!(
            "SELECT {ROW_FIELDS} FROM type::record('project_cards', <uuid>$id) \
             WHERE project_id = $project_id"
        );
        let vars = json!({ "id": id, "project_id": project_id });
        self.store.find_row(&query, vars).await
    }

    async fn create_card(
        &self,
        (project_id, status_id): (Uuid, Uuid),
        fields: &CardFields,
    ) -> Result<Option<ProjectCard>> {
        let vars = json!({
            "id": Uuid::new_v4(), "project_id": project_id, "status_id": status_id,
            "fields": fields, "max": MOST_CARDS
        });
        run_with_retries(|| self.store.find_row(CREATE_CARD, vars.clone())).await
    }

    async fn save_card(&self, id: Uuid, change: &CardChange) -> Result<()> {
        let vars = json!({ "id": id, "fields": change.0 });
        self.store.run(SAVE_CARD, vars).await
    }

    async fn move_card(&self, project_id: Uuid, turn: CardMove) -> Result<bool> {
        let vars = json!({
            "id": turn.card_id, "project_id": project_id, "status_id": turn.status_id,
            "place": turn.place
        });
        self.run_turn(MOVE_CARD, vars).await
    }

    async fn delete_card(&self, project_id: Uuid, id: Uuid) -> Result<()> {
        let vars = json!({ "id": id, "project_id": project_id });
        self.store.run(DELETE_CARD, vars).await
    }
}

impl SurrealFolderRepository {
    pub(super) async fn run_turn(&self, query: &str, vars: Value) -> Result<bool> {
        let run = || self.store.load_count(query, vars.clone());
        Ok(run_with_retries(run).await? > 0)
    }
}
