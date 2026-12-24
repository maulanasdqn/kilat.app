use chrono::{DateTime, Utc};

use super::job_status::JobStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobOptions {
    pub priority: i16,
    pub max_retries: i32,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobQuery {
    pub status: Option<JobStatus>,
    pub limit: i64,
    pub offset: i64,
}
