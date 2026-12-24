use chrono::Utc;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{watch, OwnedSemaphorePermit, Semaphore};
use tracing::{error, info};

use crate::domain::port::{
    JobQueue, JobRepository, JobRowSaver, ProfileSelection, ProxySelection, ResponseCache, Scraper,
    TenantRepository, UsageRepository,
};
use crate::infrastructure::dedup::InflightDedup;
use crate::infrastructure::domain_throttle::DomainThrottle;
use crate::infrastructure::metrics::MetricsCollector;
use crate::infrastructure::webhook::WebhookDelivery;

const JOB_TTL_HOURS: i64 = 72;
const MAINTENANCE_INTERVAL: Duration = Duration::from_secs(5);
const PERMIT_RETRY: Duration = Duration::from_millis(50);
const DEQUEUE_TIMEOUT_SECS: f64 = 2.0;
const DEQUEUE_ERROR_PAUSE: Duration = Duration::from_secs(1);

pub struct Worker {
    pub(super) queue: Arc<dyn JobQueue>,
    pub(super) job_repo: Arc<dyn JobRepository>,
    pub(super) tenant_repo: Arc<dyn TenantRepository>,
    pub(super) usage_repo: Arc<dyn UsageRepository>,
    pub(super) proxy_selector: Arc<dyn ProxySelection>,
    pub(super) profile_rotator: Arc<dyn ProfileSelection>,
    pub(super) scrape_client: Arc<dyn Scraper>,
    pub(super) response_cache: Arc<dyn ResponseCache>,
    pub(super) dedup: Arc<InflightDedup>,
    pub(super) domain_throttle: Arc<DomainThrottle>,
    pub(super) metrics: Arc<MetricsCollector>,
    pub(super) webhook: Arc<WebhookDelivery>,
    pub(super) row_saver: Arc<dyn JobRowSaver>,
    concurrency: usize,
    shutdown_rx: watch::Receiver<bool>,
}

pub struct WorkerPorts {
    pub queue: Arc<dyn JobQueue>,
    pub job_repo: Arc<dyn JobRepository>,
    pub tenant_repo: Arc<dyn TenantRepository>,
    pub usage_repo: Arc<dyn UsageRepository>,
    pub proxy_selector: Arc<dyn ProxySelection>,
    pub profile_rotator: Arc<dyn ProfileSelection>,
    pub scrape_client: Arc<dyn Scraper>,
    pub response_cache: Arc<dyn ResponseCache>,
    pub dedup: Arc<InflightDedup>,
    pub domain_throttle: Arc<DomainThrottle>,
    pub metrics: Arc<MetricsCollector>,
    pub webhook: Arc<WebhookDelivery>,
    pub row_saver: Arc<dyn JobRowSaver>,
}

impl Worker {
    pub fn new(ports: WorkerPorts, concurrency: usize, shutdown_rx: watch::Receiver<bool>) -> Self {
        Self {
            queue: ports.queue,
            job_repo: ports.job_repo,
            tenant_repo: ports.tenant_repo,
            usage_repo: ports.usage_repo,
            proxy_selector: ports.proxy_selector,
            profile_rotator: ports.profile_rotator,
            scrape_client: ports.scrape_client,
            response_cache: ports.response_cache,
            dedup: ports.dedup,
            domain_throttle: ports.domain_throttle,
            metrics: ports.metrics,
            webhook: ports.webhook,
            row_saver: ports.row_saver,
            concurrency,
            shutdown_rx,
        }
    }

    pub async fn run(self: Arc<Self>) {
        info!(concurrency = self.concurrency, "worker started");
        let semaphore = Arc::new(Semaphore::new(self.concurrency));
        self.start_maintenance();
        loop {
            if *self.shutdown_rx.borrow() {
                self.wait_for_jobs(&semaphore).await;
                break;
            }
            let Ok(permit) = semaphore.clone().try_acquire_owned() else {
                tokio::time::sleep(PERMIT_RETRY).await;
                continue;
            };
            self.take_next_job(permit).await;
        }
    }

    fn start_maintenance(self: &Arc<Self>) {
        let worker = Arc::clone(self);
        let mut shutdown = self.shutdown_rx.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(MAINTENANCE_INTERVAL);
            loop {
                tokio::select! {
                    _ = interval.tick() => worker.run_maintenance().await,
                    _ = shutdown.changed() => break,
                }
            }
        });
    }

    async fn wait_for_jobs(&self, semaphore: &Semaphore) {
        info!("worker shutting down, waiting for in-flight jobs");
        let _ = semaphore.acquire_many(self.concurrency as u32).await;
        info!("all in-flight jobs finished");
    }

    async fn take_next_job(self: &Arc<Self>, permit: OwnedSemaphorePermit) {
        match self.queue.dequeue(DEQUEUE_TIMEOUT_SECS).await {
            Ok(Some(job_id)) => {
                let worker = Arc::clone(self);
                tokio::spawn(async move {
                    if let Err(e) = worker.run_job(job_id).await {
                        error!("job {job_id} processing error: {e}");
                    }
                    drop(permit);
                });
            }
            Ok(None) => drop(permit),
            Err(e) => {
                drop(permit);
                error!("dequeue error: {e}");
                tokio::time::sleep(DEQUEUE_ERROR_PAUSE).await;
            }
        }
    }

    async fn run_maintenance(&self) {
        if let Ok(expired) = self.response_cache.delete_expired().await {
            if expired > 0 {
                info!("Deleted {expired} expired cache entries.");
            }
        }
        let cutoff = Utc::now() - chrono::Duration::hours(JOB_TTL_HOURS);
        if let Ok(purged) = self.job_repo.delete_completed_before(cutoff).await {
            if purged > 0 {
                info!("purged {purged} old completed/dead jobs");
            }
        }
    }
}
