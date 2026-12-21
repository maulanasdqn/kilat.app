use serde::Serialize;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

use super::pagination::PaginationMeta;
use crate::domain::entity::Job;

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedJobs {
    pub data: Vec<Job>,
    pub pagination: PaginationMeta,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "kilat.app API",
        version = "0.1.0",
        description = "Web scraping platform API"
    ),
    paths(
        super::health::health,
        super::health::readiness,
        super::jobs_extra::scrape_simple,
        super::jobs::create_job,
        super::jobs::list_jobs,
        super::jobs::get_job,
        super::jobs::cancel_job,
        super::jobs_extra::create_batch,
        super::jobs_extra::retry_job,
        super::jobs_extra::update_priority,
        super::jobs_extra::scrape_sync,
        super::results::get_result,
        super::results::get_screenshot,
        super::usage::get_usage,
        super::crawl::create_crawl,
    ),
    components(schemas(
        crate::domain::entity::Tenant,
        crate::domain::entity::TenantPlan,
        crate::domain::entity::Job,
        crate::domain::entity::ScrapeJobRequest,
        crate::domain::entity::ScrapeJobResult,
        crate::domain::entity::WorkflowStep,
        crate::domain::entity::ProxyStrategy,
        crate::domain::entity::ProfileStrategy,
        crate::domain::entity::UsageRecord,
        crate::domain::entity_ext::CrawlRequest,
        crate::domain::entity_ext::CrawlResponse,
        crate::domain::job_status::JobStatus,
        super::jobs::CreateJobRequest,
        super::jobs_extra::SimpleScrapeRequest,
        super::jobs_extra::SimpleScrapeResponse,
        super::jobs_extra::BatchRequest,
        super::jobs_extra::BatchResponse,
        super::jobs_extra::UpdatePriorityRequest,
        super::usage::UsageSummary,
        PaginatedJobs,
        super::pagination::PaginationMeta,
        super::health::ReadinessResponse,
        super::health::ReadinessChecks,
        super::health::CheckResult,
    )),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Jobs", description = "Scrape job management"),
        (name = "Results", description = "Job result retrieval"),
        (name = "Crawl", description = "Multi-page crawl"),
        (name = "Usage", description = "Usage tracking"),
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "api_key",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("X-Api-Key"))),
        );
    }
}
