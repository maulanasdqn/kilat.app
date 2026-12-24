use async_trait::async_trait;
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::warn;

use crate::domain::entity::CarrierDetails;
use crate::domain::error::DomainError;
use crate::domain::port::CarrierSource;
use crate::infrastructure::circuit_breaker::CircuitBreaker;

pub struct ProxyApi {
    http: Client,
    base_url: String,
    cache: Arc<RwLock<Option<CachedCarriers>>>,
    circuit_breaker: CircuitBreaker,
}

struct CachedCarriers {
    carriers: Vec<CarrierDetails>,
    fetched_at: std::time::Instant,
}

const CACHE_TTL: Duration = Duration::from_secs(30);

impl ProxyApi {
    pub fn new(base_url: &str) -> Self {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .pool_max_idle_per_host(5)
            .pool_idle_timeout(Duration::from_secs(30))
            .tcp_keepalive(Duration::from_secs(15))
            .build()
            .expect("failed to build proxy api http client");

        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            cache: Arc::new(RwLock::new(None)),
            circuit_breaker: CircuitBreaker::new("proxy_api", 5, Duration::from_secs(30)),
        }
    }

    async fn fetch_carriers(&self) -> Result<Vec<CarrierDetails>, DomainError> {
        if !self.circuit_breaker.is_call_permitted() {
            return Err(DomainError::Upstream(format!(
                "circuit breaker '{}' is open — proxy service appears down",
                self.circuit_breaker.name()
            )));
        }

        let response = self
            .http
            .get(format!("{}/api/carriers", self.base_url))
            .send()
            .await
            .map_err(|e| {
                self.circuit_breaker.record_failure();
                DomainError::Upstream(format!("proxy service: {e}"))
            })?;

        if !response.status().is_success() {
            let status = response.status();
            if status.is_server_error() {
                self.circuit_breaker.record_failure();
            }
            return Err(DomainError::Upstream(format!(
                "proxy service returned {status}"
            )));
        }

        self.circuit_breaker.record_success();

        response
            .json()
            .await
            .map_err(|e| DomainError::Upstream(format!("proxy service decode: {e}")))
    }
}

#[async_trait]
impl CarrierSource for ProxyApi {
    async fn list_carriers(&self) -> Result<Vec<CarrierDetails>, DomainError> {
        {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.as_ref() {
                if cached.fetched_at.elapsed() < CACHE_TTL {
                    return Ok(cached.carriers.clone());
                }
            }
        }

        match self.fetch_carriers().await {
            Ok(carriers) => {
                let mut cache = self.cache.write().await;
                *cache = Some(CachedCarriers {
                    carriers: carriers.clone(),
                    fetched_at: std::time::Instant::now(),
                });
                Ok(carriers)
            }
            Err(e) => {
                warn!("failed to refresh carriers, using stale cache: {e}");
                let cache = self.cache.read().await;
                if let Some(cached) = cache.as_ref() {
                    return Ok(cached.carriers.clone());
                }
                Err(e)
            }
        }
    }
}
