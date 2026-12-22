use std::time::Duration;

use kilat_core::domain::entity::Job;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::job_status::JobStatus;
use uuid::Uuid;

use super::AppState;

const FIRST_POLL_DELAY: Duration = Duration::from_millis(100);
const MAX_POLL_DELAY: Duration = Duration::from_secs(2);

pub async fn wait_for_job(
    state: &AppState,
    job_id: Uuid,
    timeout: Duration,
) -> Result<Option<Job>, DomainError> {
    let deadline = tokio::time::Instant::now() + timeout;
    let mut delay = FIRST_POLL_DELAY;
    while tokio::time::Instant::now() < deadline {
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(MAX_POLL_DELAY);
        let job = state
            .job_repo
            .find_by_id(job_id)
            .await?
            .ok_or_else(|| DomainError::NotFound(format!("job {job_id}")))?;
        if is_finished(job.status) {
            return Ok(Some(job));
        }
    }
    Ok(None)
}

fn is_finished(status: JobStatus) -> bool {
    matches!(
        status,
        JobStatus::Completed | JobStatus::Failed | JobStatus::Dead
    )
}
