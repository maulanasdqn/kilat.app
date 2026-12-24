use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{validate_found, SurrealStore};
use crate::domain::job_status::JobStatus;
use crate::domain::port::Result;

pub const JOB_FILTER: &str =
    "(!$status OR status = $status) AND (!$tenant_id OR tenant_id = $tenant_id)";
const UPDATE_JOB: &str = "UPDATE type::record('jobs', <uuid>$id) MERGE $changes \
    RETURN VALUE record::id(id)";

#[derive(Debug, Clone, Copy)]
pub struct JobFilter {
    pub status: Option<JobStatus>,
    pub tenant_id: Option<Uuid>,
}

pub struct JobUpdate<'a> {
    pub assignments: &'a str,
    pub vars: Value,
}

impl JobFilter {
    pub fn to_vars(self) -> Value {
        json!({ "status": self.status, "tenant_id": self.tenant_id })
    }
}

pub fn build_job_vars(filter: JobFilter, limit: i64, offset: i64) -> Value {
    let mut vars = filter.to_vars();
    vars["limit"] = json!(limit);
    vars["offset"] = json!(offset);
    vars
}

pub async fn count_jobs(store: &SurrealStore, filter: JobFilter) -> Result<i64> {
    let query = format!("RETURN count(SELECT id FROM jobs WHERE {JOB_FILTER})");
    store.load_count(&query, filter.to_vars()).await
}

pub async fn update_job(store: &SurrealStore, id: Uuid, changes: Value) -> Result<()> {
    let updated: Vec<String> = store
        .load_rows(UPDATE_JOB, json!({ "id": id, "changes": changes }))
        .await?;
    validate_found(updated.len(), "job", id)
}

pub async fn update_job_with(store: &SurrealStore, id: Uuid, update: JobUpdate<'_>) -> Result<()> {
    let assignments = update.assignments;
    let query = format!(
        "UPDATE type::record('jobs', <uuid>$id) SET {assignments} RETURN VALUE record::id(id)"
    );
    let mut all_vars = update.vars;
    all_vars["id"] = json!(id);
    let updated: Vec<String> = store.load_rows(&query, all_vars).await?;
    validate_found(updated.len(), "job", id)
}

pub async fn delete_finished_before(store: &SurrealStore, before: DateTime<Utc>) -> Result<u64> {
    let query = "DELETE jobs WHERE status IN ['completed', 'dead'] \
        AND completed_at < <datetime>$before RETURN BEFORE";
    let deleted: Vec<Value> = store.load_rows(query, json!({ "before": before })).await?;
    Ok(u64::try_from(deleted.len()).unwrap_or(u64::MAX))
}
