use async_trait::async_trait;
use chrono::{DateTime, Utc};
use kilat_core::domain::entity::{Job, ScrapeJobRequest, ScrapeJobResult};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::job_options::{JobOptions, JobQuery};
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::port::JobRepository;
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Default)]
pub struct MockJobRepository {
    pub jobs: Mutex<Vec<Job>>,
    pub extracted: Mutex<Option<serde_json::Value>>,
}

impl MockJobRepository {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build_finished(extracted: serde_json::Value) -> Self {
        Self {
            extracted: Mutex::new(Some(extracted)),
            ..Self::default()
        }
    }
}

#[async_trait]
impl JobRepository for MockJobRepository {
    async fn create(
        &self,
        tenant_id: Uuid,
        request: &ScrapeJobRequest,
        options: &JobOptions,
    ) -> Result<Job, DomainError> {
        let JobOptions {
            priority,
            max_retries,
            scheduled_at,
        } = *options;
        let extracted = self.extracted.lock().unwrap().clone();
        let job = Job {
            id: Uuid::new_v4(),
            tenant_id,
            status: match (&extracted, scheduled_at) {
                (Some(_), _) => JobStatus::Completed,
                (None, Some(_)) => JobStatus::Scheduled,
                (None, None) => JobStatus::Pending,
            },
            priority,
            request: serde_json::to_value(request).unwrap(),
            result: extracted
                .as_ref()
                .map(|extracted| serde_json::json!({ "extracted": extracted })),
            carrier_id: None,
            profile_name: None,
            attempts: 0,
            max_retries,
            scheduled_at,
            started_at: None,
            completed_at: None,
            error: None,
            created_at: Utc::now(),
        };
        self.jobs.lock().unwrap().push(job.clone());
        Ok(job)
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Job>, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs.iter().find(|j| j.id == id).cloned())
    }

    async fn list_by_tenant(
        &self,
        tenant_id: Uuid,
        query: &JobQuery,
    ) -> Result<Vec<Job>, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs
            .iter()
            .filter(|j| j.tenant_id == tenant_id)
            .filter(|j| query.status.is_none_or(|s| j.status == s))
            .skip(query.offset as usize)
            .take(query.limit as usize)
            .cloned()
            .collect())
    }

    async fn set_running(
        &self,
        id: Uuid,
        carrier_id: Option<Uuid>,
        profile_name: &str,
    ) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
            j.status = JobStatus::Running;
            j.carrier_id = carrier_id;
            j.profile_name = Some(profile_name.to_string());
            j.started_at = Some(Utc::now());
            Ok(())
        } else {
            Err(DomainError::NotFound("job".into()))
        }
    }
    async fn set_completed(&self, id: Uuid, result: &ScrapeJobResult) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
            j.status = JobStatus::Completed;
            j.result = Some(serde_json::to_value(result).unwrap());
            j.completed_at = Some(Utc::now());
            Ok(())
        } else {
            Err(DomainError::NotFound("job".into()))
        }
    }
    async fn set_failed(&self, id: Uuid, error: &str, attempts: i32) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
            j.error = Some(error.to_string());
            j.attempts = attempts;
            Ok(())
        } else {
            Err(DomainError::NotFound("job".into()))
        }
    }
    async fn set_status(&self, id: Uuid, status: JobStatus) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
            j.status = status;
            Ok(())
        } else {
            Err(DomainError::NotFound("job".into()))
        }
    }
    async fn count_running_for_tenant(&self, tenant_id: Uuid) -> Result<i64, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs
            .iter()
            .filter(|j| j.tenant_id == tenant_id && j.status == JobStatus::Running)
            .count() as i64)
    }

    async fn count_by_tenant(
        &self,
        tenant_id: Uuid,
        status: Option<JobStatus>,
    ) -> Result<i64, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs
            .iter()
            .filter(|j| j.tenant_id == tenant_id)
            .filter(|j| status.is_none_or(|s| j.status == s))
            .count() as i64)
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        let len_before = jobs.len();
        jobs.retain(|j| j.id != id);
        if jobs.len() == len_before {
            Err(DomainError::NotFound("job".into()))
        } else {
            Ok(())
        }
    }

    async fn delete_completed_before(&self, _before: DateTime<Utc>) -> Result<u64, DomainError> {
        Ok(0)
    }
    async fn update_priority(&self, id: Uuid, priority: i16) -> Result<(), DomainError> {
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(j) = jobs.iter_mut().find(|j| j.id == id) {
            j.priority = priority;
            Ok(())
        } else {
            Err(DomainError::NotFound("job".into()))
        }
    }
    async fn list_all(
        &self,
        tenant_id: Option<Uuid>,
        query: &JobQuery,
    ) -> Result<Vec<Job>, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs
            .iter()
            .filter(|j| query.status.is_none_or(|s| j.status == s))
            .filter(|j| tenant_id.is_none_or(|t| j.tenant_id == t))
            .skip(query.offset as usize)
            .take(query.limit as usize)
            .cloned()
            .collect())
    }
    async fn count_all(
        &self,
        status: Option<JobStatus>,
        tenant_id: Option<Uuid>,
    ) -> Result<i64, DomainError> {
        let jobs = self.jobs.lock().unwrap();
        Ok(jobs
            .iter()
            .filter(|j| status.is_none_or(|s| j.status == s))
            .filter(|j| tenant_id.is_none_or(|t| j.tenant_id == t))
            .count() as i64)
    }
}
