mod job_repo;
mod job_repo_queries;
mod marketing_page;
mod marketing_repo;
mod tenant_repo;
mod usage_repo;
mod video_repo;

pub use job_repo::PgJobRepository;
pub use marketing_repo::PgMarketingRepository;
pub use tenant_repo::PgTenantRepository;
pub use usage_repo::PgUsageRepository;
pub use video_repo::PgVideoRepository;

fn map_sqlx_error(err: sqlx::Error) -> crate::domain::error::DomainError {
    crate::domain::error::DomainError::Internal(err.into())
}
