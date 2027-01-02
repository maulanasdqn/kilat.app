use std::time::Duration;

use kilat_core::domain::entity::{Job, ScrapeJobRequest};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::job_options::JobOptions;
use kilat_core::domain::source_search::{SearchState, SearchTopic, SourceSearch};
use kilat_sources::collect::{build_job_request, CollectRequest};
use uuid::Uuid;

use crate::http::AppState;

const POLL_DELAY: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy)]
pub struct SearchStart {
    pub priority: i16,
    pub tries: i32,
}

impl SearchStart {
    fn build_options(self) -> JobOptions {
        JobOptions {
            priority: self.priority,
            max_retries: self.tries,
            scheduled_at: None,
        }
    }
}

pub async fn start_job(
    state: &AppState,
    catalog_id: Uuid,
    (request, start): (&ScrapeJobRequest, SearchStart),
) -> Result<Job, DomainError> {
    let options = start.build_options();
    let job = state.job_repo.create(catalog_id, request, &options).await?;
    state.queue.enqueue(job.id, start.priority).await?;
    Ok(job)
}

async fn start_topic_job(
    state: &AppState,
    catalog_id: Uuid,
    (topic, request, start): (&SearchTopic, &ScrapeJobRequest, SearchStart),
) -> Result<(), DomainError> {
    let options = start.build_options();
    let job = state.job_repo.create(catalog_id, request, &options).await?;
    let searches = &state.marketing.brand_state.searches;
    searches
        .save_search_job(catalog_id, (topic, job.id))
        .await?;
    state.queue.enqueue(job.id, start.priority).await
}

pub fn is_source_open(state: &AppState, source: &str) -> bool {
    state.marketing.brand_state.switch.is_open(source)
}

pub async fn start_source(
    state: &AppState,
    catalog_id: Uuid,
    (request, start): (&CollectRequest, SearchStart),
) -> Result<bool, DomainError> {
    let job_request = build_job_request(request)?;
    let topic = request.build_topic();
    if !is_source_open(state, &topic.source) {
        return Ok(false);
    }
    let searches = &state.marketing.brand_state.searches;
    let turn = (&topic, start.priority);
    if !searches.try_start_search(catalog_id, turn).await? {
        return Ok(false);
    }
    let started = start_topic_job(state, catalog_id, (&topic, &job_request, start)).await;
    if started.is_err() {
        searches.delete_search(catalog_id, &topic).await?;
    }
    started.map(|()| true)
}

pub async fn wait_for_source(
    state: &AppState,
    catalog_id: Uuid,
    (topic, timeout): (&SearchTopic, Duration),
) -> Result<Option<SourceSearch>, DomainError> {
    let searches = &state.marketing.brand_state.searches;
    let deadline = tokio::time::Instant::now() + timeout;
    while tokio::time::Instant::now() < deadline {
        let found = searches.find_search(catalog_id, topic).await?;
        let is_finished = found
            .as_ref()
            .is_none_or(|search| search.state != SearchState::Running);
        if is_finished {
            return Ok(found);
        }
        tokio::time::sleep(POLL_DELAY).await;
    }
    Ok(None)
}
