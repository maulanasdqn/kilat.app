use super::mocks::{
    MockJobQueue, MockJobRepository, MockUsageRepository, ALL_JOBS, DEFAULT_OPTIONS,
};
use crate::application::scrape_service::QueuedScrapeService;
use crate::application::scrape_service::ScrapePorts;
use crate::domain::entity::*;
use crate::domain::error::DomainError;
use crate::domain::port::ScrapeService;
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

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

fn build_service() -> QueuedScrapeService {
    let queue = Arc::new(MockJobQueue::new(true));
    let repo = Arc::new(MockJobRepository::new(0));
    let usage = Arc::new(MockUsageRepository);
    QueuedScrapeService::new(ScrapePorts {
        job_repo: repo,
        queue: queue.clone(),
        usage_repo: usage,
        rate_limiter: queue,
    })
}

#[tokio::test]
async fn submit_rejects_private_ip() {
    let service = build_service();
    let tenant = test_tenant();
    let err = service
        .submit_job(
            &tenant,
            &test_request("http://127.0.0.1/admin"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
    let err = service
        .submit_job(
            &tenant,
            &test_request("http://10.0.0.1:8080"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}

#[tokio::test]
async fn submit_rejects_invalid_scheme() {
    let service = build_service();
    let err = service
        .submit_job(
            &test_tenant(),
            &test_request("ftp://example.com/file"),
            &DEFAULT_OPTIONS,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}

#[tokio::test]
async fn list_jobs_by_tenant() {
    let service = build_service();
    let (tenant_a, tenant_b) = (test_tenant(), test_tenant());
    let request = test_request("https://example.com");
    service
        .submit_job(&tenant_a, &request, &DEFAULT_OPTIONS)
        .await
        .unwrap();
    service
        .submit_job(&tenant_a, &request, &DEFAULT_OPTIONS)
        .await
        .unwrap();
    service
        .submit_job(&tenant_b, &request, &DEFAULT_OPTIONS)
        .await
        .unwrap();
    assert_eq!(
        service
            .list_jobs(tenant_a.id, &ALL_JOBS)
            .await
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        service
            .list_jobs(tenant_b.id, &ALL_JOBS)
            .await
            .unwrap()
            .len(),
        1
    );
}
