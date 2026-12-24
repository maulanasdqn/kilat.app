use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::sync::watch;

use kilat_core::adapter::media_setup::build_media_store;
use kilat_core::adapter::surreal::{
    SurrealInflightLock, SurrealJobRepository, SurrealMarketingRepository, SurrealResponseCache,
    SurrealSearchRepository, SurrealShopRepository, SurrealStore, SurrealTenantRepository,
    SurrealUsageRepository,
};
use kilat_core::application::image_mirror::ImageMirror;
use kilat_core::domain::port::{JobQueue, ProfileSelection, ProxySelection, ResponseCache};
use kilat_core::infrastructure::clients::browser::BrowserScraper;
use kilat_core::infrastructure::clients::proxy_api::ProxyApi;
use kilat_core::infrastructure::dedup::InflightDedup;
use kilat_core::infrastructure::domain_throttle::DomainThrottle;
use kilat_core::infrastructure::intelligence::profile_rotator::ProfileRotator;
use kilat_core::infrastructure::intelligence::proxy_selector::{ProxyEndpoint, ProxySelector};
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::amqp_queue::{AmqpConfig, AmqpQueue};
use kilat_core::infrastructure::queue::worker::{Worker, WorkerPorts};
use kilat_core::infrastructure::webhook::WebhookDelivery;

use kilat_sources::search_saver::{SaverPorts, SearchSaver};

use crate::worker_settings::WorkerSettings;

struct ScrapePorts {
    proxy_selector: Arc<dyn ProxySelection>,
    profile_rotator: Arc<dyn ProfileSelection>,
    browser: Arc<BrowserScraper>,
}

fn build_scrape_ports(settings: &WorkerSettings) -> ScrapePorts {
    let proxy_api = Arc::new(ProxyApi::new(&settings.proxy_api_url));
    let browser = Arc::new(BrowserScraper::new(
        &settings.browser_url,
        settings.browser_api_key.clone(),
    ));
    let endpoint = ProxyEndpoint {
        host: settings.proxy_host.clone(),
        port: settings.proxy_port,
        password: settings.proxy_pass.clone(),
    };
    let proxy_selector: Arc<dyn ProxySelection> = Arc::new(ProxySelector::new(proxy_api, endpoint));
    let profile_rotator: Arc<dyn ProfileSelection> = Arc::new(ProfileRotator::new(browser.clone()));
    ScrapePorts {
        proxy_selector,
        profile_rotator,
        browser,
    }
}

async fn connect_job_queue(concurrency: usize) -> Result<Arc<dyn JobQueue>> {
    let prefetch = u16::try_from(concurrency).unwrap_or(u16::MAX);
    let queue = AmqpQueue::connect(AmqpConfig::from_env(prefetch))
        .await
        .context("Could not connect to RabbitMQ. Check AMQP_URL.")?;
    Ok(Arc::new(queue))
}

fn build_search_saver(store: &SurrealStore) -> Result<SearchSaver> {
    let marketing = Arc::new(SurrealMarketingRepository::new(store.clone()));
    let images = ImageMirror::new(build_media_store()?, marketing.clone());
    Ok(SearchSaver::new(SaverPorts {
        marketing,
        shops: Arc::new(SurrealShopRepository::new(store.clone())),
        searches: Arc::new(SurrealSearchRepository::new(store.clone())),
        images: Arc::new(images),
    }))
}

pub async fn build_worker(
    store: &SurrealStore,
    settings: &WorkerSettings,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<(Arc<Worker>, Arc<MetricsCollector>)> {
    let queue = connect_job_queue(settings.concurrency).await?;
    let response_cache: Arc<dyn ResponseCache> =
        Arc::new(SurrealResponseCache::new(store.clone(), settings.cache_ttl));
    let lock = Arc::new(SurrealInflightLock::new(store.clone()));
    let metrics = Arc::new(MetricsCollector::new());
    let ports = build_scrape_ports(settings);
    let worker_ports = WorkerPorts {
        queue,
        job_repo: Arc::new(SurrealJobRepository::new(store.clone())),
        tenant_repo: Arc::new(SurrealTenantRepository::new(store.clone())),
        usage_repo: Arc::new(SurrealUsageRepository::new(store.clone())),
        proxy_selector: ports.proxy_selector,
        profile_rotator: ports.profile_rotator,
        scrape_client: ports.browser,
        response_cache,
        dedup: Arc::new(InflightDedup::new(lock)),
        domain_throttle: Arc::new(DomainThrottle::new(settings.domain_max_rpm)),
        metrics: metrics.clone(),
        webhook: Arc::new(WebhookDelivery::new()),
        row_saver: Arc::new(build_search_saver(store)?),
    };
    let worker = Worker::new(worker_ports, settings.concurrency, shutdown_rx);
    Ok((Arc::new(worker), metrics))
}
