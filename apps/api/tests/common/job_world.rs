use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use kilat_core::adapter::memory::MemoryMailer;
use kilat_core::domain::entity::{Job, ScrapeJobResult};
use kilat_core::domain::port::JobRowSaver;
use kilat_sources::search_saver::{SaverPorts, SearchSaver};
use serde_json::Value;
use tower::ServiceExt;

use super::{
    account_world, build_job_app, build_marketing_state, read_json_body, test_tenant,
    MockJobRepository, MockTenantRepository,
};

pub struct JobWorld {
    pub app: Router,
    pub jobs: Arc<MockJobRepository>,
    pub saver: Arc<SearchSaver>,
}

pub fn build_result(extracted: Value) -> ScrapeJobResult {
    ScrapeJobResult {
        final_url: "https://a.example".into(),
        http_status: 200,
        html_length: 10,
        html: None,
        extracted,
        screenshot_base64: None,
        blocked: false,
        proxy_used: None,
        profile_used: "test".into(),
        elapsed_ms: 1,
        attempts: 1,
    }
}

impl JobWorld {
    pub fn build() -> Self {
        let marketing = build_marketing_state();
        let saver = SearchSaver::new(SaverPorts {
            marketing: marketing.repository.clone(),
            shops: marketing.shops.clone(),
            searches: marketing.brand_state.searches.clone(),
            images: marketing.images.clone(),
        });
        let jobs = Arc::new(MockJobRepository::new());
        let mailer = Arc::new(MemoryMailer::default());
        let accounts = account_world::build_accounts(mailer, None);
        let tenants = Arc::new(MockTenantRepository::with_tenant(test_tenant()));
        Self {
            app: build_job_app(jobs.clone(), (tenants, marketing, accounts)),
            jobs,
            saver: Arc::new(saver),
        }
    }

    pub fn list_jobs(&self) -> Vec<Job> {
        self.jobs.jobs.lock().expect("The jobs are locked.").clone()
    }

    pub async fn save_job(&self, job: &Job, extracted: Value) {
        let saved = self.saver.save_rows(job, &build_result(extracted)).await;
        saved.expect("The rows of the job did not save.");
    }

    pub async fn send(&self, (method, path): (&str, &str), body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"))
            .header("x-api-key", "sk_test_key_123")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("The request is not valid.");
        let response = self.app.clone().oneshot(request).await;
        let response = response.expect("The app did not answer.");
        let status = response.status();
        if status == StatusCode::NO_CONTENT {
            return (status, Value::Null);
        }
        (status, read_json_body(response.into_body()).await)
    }
}
