use async_trait::async_trait;
use reqwest::header::RETRY_AFTER;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::warn;

use super::browser_busy::{find_busy_pause, BUSY_TRIES};
use super::browser_types::{BrowserScrapeRequest, BrowserScrapeResponse};
use crate::domain::entity::{ScrapeJobRequest, ScrapeJobResult};
use crate::domain::error::DomainError;
use crate::domain::port::Scraper;
use crate::infrastructure::circuit_breaker::CircuitBreaker;

pub struct BrowserScraper {
    http: Client,
    base_url: String,
    api_key: Option<String>,
    profile_cache: Arc<RwLock<Option<CachedProfiles>>>,
    circuit_breaker: CircuitBreaker,
}

struct CachedProfiles {
    profiles: Vec<String>,
    fetched_at: std::time::Instant,
}

const PROFILE_CACHE_TTL: Duration = Duration::from_mins(1);
const IDLE_CONNECTIONS_PER_HOST: usize = 0;

enum ScrapeAnswer {
    Done(BrowserScrapeResponse),
    Busy(Duration),
}

impl BrowserScraper {
    pub fn new(base_url: &str, api_key: Option<String>) -> Self {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(IDLE_CONNECTIONS_PER_HOST)
            .build()
            .expect("failed to build browser http client");

        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            profile_cache: Arc::new(RwLock::new(None)),
            circuit_breaker: CircuitBreaker::new("browser", 5, Duration::from_secs(30)),
        }
    }

    fn build_request(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        match &self.api_key {
            Some(key) => req.header("X-Api-Key", key),
            None => req,
        }
    }
}

impl BrowserScraper {
    async fn fetch_until_free(
        &self,
        body: &BrowserScrapeRequest<'_>,
    ) -> Result<BrowserScrapeResponse, DomainError> {
        for _ in 0..BUSY_TRIES {
            match self.fetch_scrape(body).await? {
                ScrapeAnswer::Done(response) => return Ok(response),
                ScrapeAnswer::Busy(pause) => tokio::time::sleep(pause).await,
            }
        }
        Err(DomainError::Upstream(format!(
            "browser service was busy {BUSY_TRIES} times in a row. Add Cosmium pods or lower WORKER_CONCURRENCY."
        )))
    }

    async fn fetch_scrape(
        &self,
        body: &BrowserScrapeRequest<'_>,
    ) -> Result<ScrapeAnswer, DomainError> {
        let endpoint = format!("{}/api/v1/scrape", self.base_url);
        let response = self
            .build_request(self.http.post(endpoint).json(body))
            .send()
            .await
            .map_err(|e| {
                self.circuit_breaker.record_failure();
                DomainError::Upstream(format!("browser service: {e}"))
            })?;
        let status = response.status();
        let retry_after = response.headers().get(RETRY_AFTER);
        let retry_after = retry_after.and_then(|value| value.to_str().ok());
        if let Some(pause) = find_busy_pause(status, retry_after) {
            return Ok(ScrapeAnswer::Busy(pause));
        }
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            if status.is_server_error() {
                self.circuit_breaker.record_failure();
            }
            return Err(DomainError::Upstream(format!(
                "browser service returned {status}: {text}"
            )));
        }
        response
            .json()
            .await
            .map(ScrapeAnswer::Done)
            .map_err(|e| DomainError::Upstream(format!("browser service decode: {e}")))
    }
}

#[async_trait]
impl Scraper for BrowserScraper {
    async fn scrape(
        &self,
        profile: &str,
        request: &ScrapeJobRequest,
        proxy_url: Option<&str>,
    ) -> Result<ScrapeJobResult, DomainError> {
        if !self.circuit_breaker.is_call_permitted() {
            return Err(DomainError::Upstream(format!(
                "circuit breaker '{}' is open — browser service appears down",
                self.circuit_breaker.name()
            )));
        }

        let body = BrowserScrapeRequest {
            url: &request.url,
            profile,
            screenshot: request.screenshot,
            headful: request.headful,
            wait_ms: request.wait_ms,
            extract: &request.extract,
            script: &request.script,
            wait_for_api: request.wait_for_api.as_deref(),
            workflow: &request.workflow,
            proxy: proxy_url,
            include_html: request.include_html,
            retries: 0,
            geo_sync: proxy_url.is_some(),
        };

        let result = self.fetch_until_free(&body).await?;
        self.circuit_breaker.record_success();
        if result.blocked {
            return Err(DomainError::ScrapeBlocked);
        }
        Ok(result.into())
    }

    async fn list_profiles(&self) -> Result<Vec<String>, DomainError> {
        {
            let cache = self.profile_cache.read().await;
            if let Some(cached) = cache.as_ref() {
                if cached.fetched_at.elapsed() < PROFILE_CACHE_TTL {
                    return Ok(cached.profiles.clone());
                }
            }
        }

        match self.fetch_profiles().await {
            Ok(profiles) => {
                let mut cache = self.profile_cache.write().await;
                *cache = Some(CachedProfiles {
                    profiles: profiles.clone(),
                    fetched_at: std::time::Instant::now(),
                });
                Ok(profiles)
            }
            Err(e) => {
                warn!("failed to refresh profiles, using stale cache: {e}");
                let cache = self.profile_cache.read().await;
                if let Some(cached) = cache.as_ref() {
                    return Ok(cached.profiles.clone());
                }
                Err(e)
            }
        }
    }
}

impl BrowserScraper {
    async fn fetch_profiles(&self) -> Result<Vec<String>, DomainError> {
        let response = self
            .build_request(self.http.get(format!("{}/api/v1/profiles", self.base_url)))
            .send()
            .await
            .map_err(|e| DomainError::Upstream(format!("browser profiles: {e}")))?;

        if !response.status().is_success() {
            return Err(DomainError::Upstream(format!(
                "browser profiles returned {}",
                response.status()
            )));
        }

        let body: serde_json::Value = response
            .json()
            .await
            .map_err(|e| DomainError::Upstream(format!("browser profiles decode: {e}")))?;

        if let Some(arr) = body.get("profiles").and_then(|v| v.as_array()) {
            Ok(arr
                .iter()
                .filter_map(|v| v.as_str().map(String::from))
                .collect())
        } else if let Ok(list) = serde_json::from_value::<Vec<String>>(body) {
            Ok(list)
        } else {
            Ok(vec![])
        }
    }
}
