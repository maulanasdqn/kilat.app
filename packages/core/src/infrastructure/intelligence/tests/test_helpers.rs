use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domain::entity::*;
use crate::domain::error::DomainError;
use crate::domain::port::{CarrierSource, Scraper};

use crate::infrastructure::intelligence::profile_rotator::ProfileRotator;
use crate::infrastructure::intelligence::proxy_selector::{ProxyEndpoint, ProxySelector};

pub struct MockCarriers {
    pub carriers: Vec<CarrierDetails>,
}

#[async_trait]
impl CarrierSource for MockCarriers {
    async fn list_carriers(&self) -> Result<Vec<CarrierDetails>, DomainError> {
        Ok(self.carriers.clone())
    }
}

pub struct MockScraper {
    pub profiles: Vec<String>,
}

#[async_trait]
impl Scraper for MockScraper {
    async fn scrape(
        &self,
        _: &str,
        _: &ScrapeJobRequest,
        _: Option<&str>,
    ) -> Result<ScrapeJobResult, DomainError> {
        unimplemented!()
    }
    async fn list_profiles(&self) -> Result<Vec<String>, DomainError> {
        Ok(self.profiles.clone())
    }
}

pub fn build_request(
    proxy: ProxyStrategy,
    profile: ProfileStrategy,
    geo: Option<&str>,
) -> ScrapeJobRequest {
    ScrapeJobRequest {
        url: "https://example.com".into(),
        extract: vec![],
        script: None,
        wait_for_api: None,
        workflow: vec![],
        screenshot: false,
        include_html: false,
        wait_ms: 3000,
        headful: false,
        geo: geo.map(String::from),
        proxy_strategy: proxy,
        profile_strategy: profile,
    }
}

pub fn build_carrier(name: &str, country: &str, online: bool) -> CarrierDetails {
    CarrierDetails {
        id: Uuid::new_v4(),
        name: name.into(),
        country: country.into(),
        upstream_addr: "10.0.0.1:1080".into(),
        online,
    }
}

pub fn build_selector(carriers: Vec<CarrierDetails>) -> ProxySelector {
    let carriers: Arc<dyn CarrierSource> = Arc::new(MockCarriers { carriers });
    let endpoint = ProxyEndpoint {
        host: "proxy.local".into(),
        port: 1080,
        password: "secret".into(),
    };
    ProxySelector::new(carriers, endpoint)
}

pub fn build_rotator(profiles: Vec<&str>) -> ProfileRotator {
    let scraper: Arc<dyn Scraper> = Arc::new(MockScraper {
        profiles: profiles.into_iter().map(String::from).collect(),
    });
    ProfileRotator::new(scraper)
}
