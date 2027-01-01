pub mod access;
mod account_doc;
pub mod account_requests;
pub mod account_routes;
pub mod accounts;
pub mod admin;
pub mod auth;
pub mod body_rules;
pub mod brand_choice;
pub mod brand_gate;
pub mod brand_room;
pub mod brand_waits;
pub mod crawl;
pub mod customers;
pub mod device_routes;
pub mod discord;
pub mod domain_rules;
pub mod email_change;
pub mod error;
mod free_brand;
pub mod health;
pub mod help;
pub mod job_wait;
pub mod jobs;
pub mod jobs_extra;
pub mod launch;
pub mod leaving;
pub mod left_account;
mod link_extract;
pub mod mail_routes;
pub mod marketing;
pub mod middleware;
pub mod openapi;
pub mod own_brands;
pub mod own_files;
pub mod pagination;
pub mod person_answer;
pub mod phone_routes;
pub mod post_body_rules;
pub mod projects;
pub mod removed_brands;
pub mod results;
pub mod scrape_sync;
pub mod second_step;
mod session_cookie;
mod shared_credits;
pub mod team;
pub mod team_guest;
pub mod team_invite;
pub mod tenants;
pub mod usage;
pub mod valid_json;

use std::sync::Arc;

use axum::middleware::from_fn_with_state;
use axum::routing::{get, patch, post};
use axum::Router;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use kilat_core::domain::port::{
    CarrierSource, JobQueue, JobRepository, RateLimiter, ResponseCache, ScrapeService,
    TenantRepository, UsageRepository,
};
use kilat_core::infrastructure::metrics::MetricsCollector;

pub struct ProxyConfig {
    pub proxy_host: String,
    pub proxy_port: u16,
    pub proxy_pass: String,
}

pub struct AppState {
    pub tenant_repo: Arc<dyn TenantRepository>,
    pub job_repo: Arc<dyn JobRepository>,
    pub usage_repo: Arc<dyn UsageRepository>,
    pub queue: Arc<dyn JobQueue>,
    pub rate_limiter: Arc<dyn RateLimiter>,
    pub carrier_client: Arc<dyn CarrierSource>,
    pub scrape_service: Arc<dyn ScrapeService>,
    pub response_cache: Arc<dyn ResponseCache>,
    pub proxy_config: ProxyConfig,
    pub admin_key: String,
    pub metrics: Arc<MetricsCollector>,
    pub marketing: marketing::MarketingState,
    pub accounts: accounts::AccountState,
}

fn build_admin_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/tenants",
            get(tenants::list_tenants).post(tenants::create_tenant),
        )
        .route("/tenants/{id}", patch(tenants::update_tenant))
        .route(
            "/tenants/{id}/regenerate-key",
            post(tenants::regenerate_key),
        )
        .route("/queue/stats", get(admin::get_queue_stats))
        .route("/queue/retry-dead", post(admin::retry_dead))
        .route("/carriers", get(admin::list_carriers))
        .route("/metrics", get(admin::get_metrics))
        .route(
            "/cache",
            get(admin::get_cache_stats).delete(admin::flush_cache),
        )
        .route("/jobs", get(admin::list_all_jobs))
}

fn build_job_routes(state: &Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/scrape", post(scrape_sync::scrape_sync))
        .route("/jobs", get(jobs::list_jobs).post(jobs::create_job))
        .route("/jobs/batch", post(jobs_extra::create_batch))
        .route("/jobs/{id}", get(jobs::get_job).delete(jobs::cancel_job))
        .route("/jobs/{id}/retry", post(jobs_extra::retry_job))
        .route("/jobs/{id}/priority", patch(jobs_extra::update_priority))
        .route("/results/{job_id}", get(results::get_result))
        .route("/results/{job_id}/screenshot", get(results::get_screenshot))
        .route("/usage", get(usage::get_usage))
        .route("/crawl", post(crawl::create_crawl))
        .merge(account_routes::build_routes())
        .merge(email_change::build_routes())
        .merge(leaving::build_routes())
        .merge(left_account::build_routes())
        .merge(own_brands::build_routes())
        .merge(team::build_routes())
        .merge(own_files::build_routes())
        .merge(projects::build_routes())
        .merge(help::build_routes())
        .merge(launch::build_routes())
        .merge(customers::build_routes())
        .merge(brand_choice::build_routes())
        .merge(mail_routes::build_routes())
        .merge(phone_routes::build_routes())
        .merge(discord::build_routes())
        .merge(second_step::build_routes())
        .merge(device_routes::build_routes())
        .merge(marketing::build_routes().route_layer(from_fn_with_state(
            state.clone(),
            brand_gate::stop_waiting_brand,
        )))
        .merge(marketing::plan_routes::build_routes())
}

const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi::ApiDoc::openapi()))
        .route("/scrape", post(jobs_extra::scrape_simple))
        .route("/api/v1/health", get(health::get_health))
        .route("/api/v1/health/ready", get(health::get_readiness))
        .nest("/api/v1/admin", build_admin_routes())
        .nest("/api/v1", build_job_routes(&state))
        .layer(RequestBodyLimitLayer::new(MAX_BODY_BYTES))
        .layer(CompressionLayer::new())
        .layer(axum::middleware::from_fn(middleware::set_request_id))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state)
}
