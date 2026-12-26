use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("This email and password do not match")]
    WrongCredentials,
    #[error("Write the code from your code app")]
    CodeMissing,
    #[error("Too many tries. Wait 15 minutes, then try again.")]
    TooManyTries,
    #[error("forbidden: {0}")]
    Forbidden(String),
    #[error("rate limit exceeded")]
    RateLimitExceeded,
    #[error("concurrency limit exceeded")]
    ConcurrencyLimitExceeded,
    #[error("tenant inactive")]
    TenantInactive,
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("quota exceeded: {0}")]
    QuotaExceeded(String),
    #[error("scrape blocked by target site")]
    ScrapeBlocked,
    #[error("not configured: {0}")]
    NotConfigured(String),
    #[error("upstream error: {0}")]
    Upstream(String),
    #[error("payment service error: {0}")]
    PaymentSilent(String),
    #[error("writer error: {0}")]
    WriterSilent(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}
