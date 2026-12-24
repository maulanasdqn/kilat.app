use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use uuid::Uuid;

use super::job_query::{
    build_job_vars, count_jobs, delete_finished_before, update_job, update_job_with, JobFilter,
    JobUpdate, JOB_FILTER,
};
use super::{validate_found, SurrealStore, ROW_FIELDS};
use crate::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::job_options::{JobOptions, JobQuery};
use crate::domain::job_status::JobStatus;
use crate::domain::port::{JobRepository, Result};

pub struct SurrealJobRepository {
    store: SurrealStore,
}

impl SurrealJobRepository {
    pub fn new(store: SurrealStore) -> Self {
        Self { store }
    }

    async fn list_jobs(&self, tenant_id: Option<Uuid>, query: &JobQuery) -> Result<Vec<Job>> {
        let filter = JobFilter {
            status: query.status,
            tenant_id,
        };
        let statement = format!(
            "SELECT {ROW_FIELDS} FROM jobs WHERE {JOB_FILTER} \
             ORDER BY created_at DESC LIMIT $limit START $offset"
        );
        let vars = build_job_vars(filter, query.limit, query.offset);
        self.store.load_rows(&statement, vars).await
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<Value> {
    serde_json::to_value(value).map_err(|err| DomainError::Internal(err.into()))
}

#[async_trait]
impl JobRepository for SurrealJobRepository {
    async fn create(
        &self,
        tenant_id: Uuid,
        request: &ScrapeJobRequest,
        options: &JobOptions,
    ) -> Result<Job> {
        let JobOptions {
            priority,
            max_retries,
            scheduled_at,
        } = *options;
        let status = if scheduled_at.is_some() {
            JobStatus::Scheduled
        } else {
            JobStatus::Pending
        };
        let query = format!(
            "CREATE type::record('jobs', rand::uuid::v4()) SET tenant_id = $tenant_id, \
             status = $status, priority = $priority, request = $request, result = NULL, \
             carrier_id = NULL, profile_name = NULL, attempts = 0, max_retries = $max_retries, \
             scheduled_at = IF $scheduled_at THEN <datetime>$scheduled_at ELSE NULL END, \
             started_at = NULL, completed_at = NULL, error = NULL, created_at = time::now() \
             RETURN {ROW_FIELDS}"
        );
        let vars = json!({
            "tenant_id": tenant_id, "status": status, "priority": priority,
            "request": to_json(request)?, "max_retries": max_retries, "scheduled_at": scheduled_at,
        });
        let created = self.store.find_row(&query, vars).await?;
        created.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no job row.").into())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>> {
        let query = format!("SELECT {ROW_FIELDS} FROM type::record('jobs', <uuid>$id)");
        self.store.find_row(&query, json!({ "id": id })).await
    }

    async fn list_by_tenant(&self, tenant_id: Uuid, query: &JobQuery) -> Result<Vec<Job>> {
        self.list_jobs(Some(tenant_id), query).await
    }

    async fn set_running(
        &self,
        id: Uuid,
        carrier_id: Option<Uuid>,
        profile_name: &str,
    ) -> Result<()> {
        let update = JobUpdate {
            assignments: "status = 'running', carrier_id = $carrier_id, \
                profile_name = $profile_name, started_at = time::now(), attempts += 1",
            vars: json!({ "carrier_id": carrier_id, "profile_name": profile_name }),
        };
        update_job_with(&self.store, id, update).await
    }

    async fn set_completed(&self, id: Uuid, result: &ScrapeJobResult) -> Result<()> {
        let update = JobUpdate {
            assignments: "status = 'completed', result = $result, completed_at = time::now()",
            vars: json!({ "result": to_json(result)? }),
        };
        update_job_with(&self.store, id, update).await
    }

    async fn set_failed(&self, id: Uuid, error: &str, attempts: i32) -> Result<()> {
        let changes = json!({ "status": JobStatus::Failed, "error": error, "attempts": attempts });
        update_job(&self.store, id, changes).await
    }

    async fn set_status(&self, id: Uuid, status: JobStatus) -> Result<()> {
        update_job(&self.store, id, json!({ "status": status })).await
    }

    async fn count_running_for_tenant(&self, tenant_id: Uuid) -> Result<i64> {
        let filter = JobFilter {
            status: Some(JobStatus::Running),
            tenant_id: Some(tenant_id),
        };
        count_jobs(&self.store, filter).await
    }

    async fn count_by_tenant(&self, tenant_id: Uuid, status: Option<JobStatus>) -> Result<i64> {
        count_jobs(
            &self.store,
            JobFilter {
                status,
                tenant_id: Some(tenant_id),
            },
        )
        .await
    }

    async fn update_priority(&self, id: Uuid, priority: i16) -> Result<()> {
        update_job(&self.store, id, json!({ "priority": priority })).await
    }

    async fn delete(&self, id: Uuid) -> Result<()> {
        let query = "DELETE type::record('jobs', <uuid>$id) RETURN BEFORE";
        let deleted: Vec<Value> = self.store.load_rows(query, json!({ "id": id })).await?;
        validate_found(deleted.len(), "job", id)
    }

    async fn delete_completed_before(&self, before: DateTime<Utc>) -> Result<u64> {
        delete_finished_before(&self.store, before).await
    }

    async fn list_all(&self, tenant_id: Option<Uuid>, query: &JobQuery) -> Result<Vec<Job>> {
        self.list_jobs(tenant_id, query).await
    }

    async fn count_all(&self, status: Option<JobStatus>, tenant_id: Option<Uuid>) -> Result<i64> {
        count_jobs(&self.store, JobFilter { status, tenant_id }).await
    }
}
