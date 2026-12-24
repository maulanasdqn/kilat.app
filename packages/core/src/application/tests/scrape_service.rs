use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use super::mocks::{MockJobQueue, MockJobRepository, MockUsageRepository, DEFAULT_OPTIONS};
use crate::application::scrape_service::{ScrapePorts, QueuedScrapeService};
use crate::domain::entity::*;
use crate::domain::error::DomainError;
use crate::domain::job_options::JobOptions;
use crate::domain::job_status::JobStatus;
use crate::domain::port::ScrapeService;

fn test_tenant() -> Tenant {
    Tenant {
        id: Uuid::new_v4(),
        email: "test@test.com".into(),
        api_key: "sk_test".into(),
        plan: TenantPlan::Pro,
        active: true,
        rate_limit_rpm: 60,
        concurrent_limit: 5,
        webhook_url: None,
        created_at: Utc::now(),
    }
}

fn test_request(url: &str) -> ScrapeJobRequest {
    ScrapeJobRequest {
        url: url.to_string(),
        extract: vec![],
        script: None,
        wait_for_api: None,
        workflow: vec![],
        screenshot: false,
        include_html: false,
        wait_ms: 3000,
        headful: false,
        geo: None,
        proxy_strategy: ProxyStrategy::Auto,
        profile_strategy: ProfileStrategy::Auto,
    }
}

fn build_service(
    rate_limit_result: bool,
    running_count: i64,
) -> (QueuedScrapeService, Arc<MockJobQueue>, Arc<MockJobRepository>) {
    let queue = Arc::new(MockJobQueue::new(rate_limit_result));
    let repo = Arc::new(MockJobRepository::new(running_count));
    let usage = Arc::new(MockUsageRepository);
    let service = QueuedScrapeService::new(ScrapePorts {
        job_repo: repo.clone(),
        queue: queue.clone(),
        usage_repo: usage,
        rate_limiter: queue.clone(),
    });
    (service, queue, repo)
}

#[tokio::test]
async fn submit_job_success() {
    let (service, queue, _) = build_service(true, 0);
    let tenant = test_tenant();
    let job = service
        .submit_job(
            &tenant,
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap();
    assert_eq!(job.tenant_id, tenant.id);
    assert_eq!(job.status, JobStatus::Pending);
    assert_eq!(queue.enqueued.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn submit_rejects_empty_url() {
    let (service, _, _) = build_service(true, 0);
    let err = service
        .submit_job(&test_tenant(), &test_request(""), &DEFAULT_OPTIONS)
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}

#[tokio::test]
async fn submit_job_rate_limited() {
    let (service, _, _) = build_service(false, 0);
    let err = service
        .submit_job(
            &test_tenant(),
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::RateLimitExceeded));
}

#[tokio::test]
async fn submit_job_concurrency_exceeded() {
    let (service, _, _) = build_service(true, 5);
    let err = service
        .submit_job(
            &test_tenant(),
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::ConcurrencyLimitExceeded));
}

#[tokio::test]
async fn submit_job_scheduled() {
    let (service, queue, _) = build_service(true, 0);
    let future = Utc::now() + chrono::Duration::hours(1);
    let options = JobOptions {
        scheduled_at: Some(future),
        ..DEFAULT_OPTIONS
    };
    let job = service
        .submit_job(
            &test_tenant(),
            &test_request("https://example.com"),
            &options,
        )
        .await
        .unwrap();
    assert_eq!(queue.enqueued.lock().unwrap().len(), 0);
    let scheduled = queue.scheduled.lock().unwrap();
    assert_eq!(scheduled.len(), 1);
    assert_eq!(scheduled[0].0, job.id);
}

#[tokio::test]
async fn get_job_success() {
    let (service, _, _) = build_service(true, 0);
    let tenant = test_tenant();
    let job = service
        .submit_job(
            &tenant,
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap();
    let fetched = service.get_job(tenant.id, job.id).await.unwrap();
    assert_eq!(fetched.id, job.id);
}

#[tokio::test]
async fn get_job_wrong_tenant() {
    let (service, _, _) = build_service(true, 0);
    let tenant = test_tenant();
    let job = service
        .submit_job(
            &tenant,
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap();
    let err = service.get_job(Uuid::new_v4(), job.id).await.unwrap_err();
    assert!(matches!(err, DomainError::NotFound(_)));
}

#[tokio::test]
async fn get_job_missing() {
    let (service, _, _) = build_service(true, 0);
    let err = service
        .get_job(Uuid::new_v4(), Uuid::new_v4())
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::NotFound(_)));
}

#[tokio::test]
async fn cancel_job_pending() {
    let (service, _, repo) = build_service(true, 0);
    let tenant = test_tenant();
    let job = service
        .submit_job(
            &tenant,
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap();
    service.cancel_job(tenant.id, job.id).await.unwrap();
    assert_eq!(repo.jobs.lock().unwrap().len(), 0);
}

#[tokio::test]
async fn cancel_job_running_rejected() {
    let (service, _, repo) = build_service(true, 0);
    let tenant = test_tenant();
    let job = service
        .submit_job(
            &tenant,
            &test_request("https://example.com"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap();
    repo.jobs.lock().unwrap().iter_mut().for_each(|j| {
        if j.id == job.id {
            j.status = JobStatus::Running;
        }
    });
    let err = service.cancel_job(tenant.id, job.id).await.unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}
