mod worker_world;

use std::sync::Arc;
use std::time::Duration;

use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealInflightLock, SurrealJobRepository, SurrealResponseCache, SurrealStore,
    SurrealTenantRepository, SurrealUsageRepository,
};
use kilat_core::domain::entity::{Job, ScrapeJobRequest};
use kilat_core::domain::job_options::JobOptions;
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::port::{JobQueue, JobRepository};
use kilat_core::infrastructure::dedup::InflightDedup;
use kilat_core::infrastructure::domain_throttle::DomainThrottle;
use kilat_core::infrastructure::metrics::MetricsCollector;
use kilat_core::infrastructure::queue::worker::{Worker, WorkerPorts};
use kilat_core::infrastructure::webhook::WebhookDelivery;
use serde_json::{json, Value};
use tokio::sync::watch;
use uuid::Uuid;
use worker_world::{build_queue, TestBrowser, TestQueue, PLACE_COUNT};

struct WorkerWorld {
    store: SurrealStore,
    jobs: Arc<SurrealJobRepository>,
    queue: Arc<TestQueue>,
    _stop: watch::Sender<bool>,
}

async fn start_world() -> Option<WorkerWorld> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config)
        .await
        .expect("SurrealDB did not connect.");
    let jobs = Arc::new(SurrealJobRepository::new(store.clone()));
    let queue = build_queue();
    let browser = Arc::new(TestBrowser);
    let lock = Arc::new(SurrealInflightLock::new(store.clone()));
    let ports = WorkerPorts {
        queue: queue.clone(),
        job_repo: jobs.clone(),
        tenant_repo: Arc::new(SurrealTenantRepository::new(store.clone())),
        usage_repo: Arc::new(SurrealUsageRepository::new(store.clone())),
        proxy_selector: browser.clone(),
        profile_rotator: browser.clone(),
        scrape_client: browser.clone(),
        response_cache: Arc::new(SurrealResponseCache::new(store.clone(), 60)),
        dedup: Arc::new(InflightDedup::new(lock)),
        domain_throttle: Arc::new(DomainThrottle::new(100)),
        metrics: Arc::new(MetricsCollector::new()),
        webhook: Arc::new(WebhookDelivery::new()),
        row_saver: browser,
    };
    let (stop, stopped) = watch::channel(false);
    tokio::spawn(Arc::new(Worker::new(ports, PLACE_COUNT, stopped)).run());
    Some(WorkerWorld {
        store,
        jobs,
        queue,
        _stop: stop,
    })
}

impl WorkerWorld {
    async fn create_job(&self, path: &str) -> Job {
        let address = format!("https://shop.example/{path}");
        let request: ScrapeJobRequest = serde_json::from_value(json!({ "url": address }))
            .expect("The test job request did not parse.");
        let options = JobOptions {
            priority: 5,
            max_retries: 2,
            scheduled_at: None,
        };
        let created = self.jobs.create(Uuid::new_v4(), &request, &options).await;
        created.expect("The job did not save.")
    }

    async fn start_job(&self, id: Uuid) {
        let added = self.queue.enqueue(id, 5).await;
        added.expect("The message did not save.");
    }

    async fn wait_for_status(&self, id: Uuid, status: JobStatus) {
        for _ in 0..200 {
            let found = self.jobs.find_by_id(id).await;
            let job = found
                .expect("The job did not load.")
                .expect("The test found no job. Check the test setup.");
            if job.status == status {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("The job did not change to {status:?}.");
    }

    async fn wait_for_free_places(&self) {
        for _ in 0..200 {
            if self.queue.open.lock().unwrap().is_empty() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("The worker still has open messages.");
    }
}

#[tokio::test]
async fn run_after_deleted_jobs() {
    let Some(world) = start_world().await else {
        return;
    };
    for _ in 0..PLACE_COUNT {
        world.start_job(Uuid::new_v4()).await;
    }
    let job = world.create_job("beans").await;
    world.start_job(job.id).await;
    world.wait_for_status(job.id, JobStatus::Completed).await;
    world.wait_for_free_places().await;
    assert!(world.queue.scheduled.lock().unwrap().is_empty());
}

#[tokio::test]
async fn stop_job_without_request() {
    let Some(world) = start_world().await else {
        return;
    };
    let job = world.create_job("cups").await;
    let broken = "UPDATE jobs SET request = { url: 7 }";
    let changed = world.store.run(broken, Value::Null).await;
    changed.expect("The change did not save.");
    world.start_job(job.id).await;
    world.wait_for_status(job.id, JobStatus::Failed).await;
    world.wait_for_free_places().await;
}

#[tokio::test]
async fn restore_message_after_error() {
    let Some(world) = start_world().await else {
        return;
    };
    let job = world.create_job("mugs").await;
    let broken = "UPDATE jobs SET attempts = 'many'";
    let changed = world.store.run(broken, Value::Null).await;
    changed.expect("The change did not save.");
    world.start_job(job.id).await;
    for _ in 0..200 {
        if !world.queue.scheduled.lock().unwrap().is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert_eq!(*world.queue.scheduled.lock().unwrap(), [job.id]);
    world.wait_for_free_places().await;
}

#[tokio::test]
async fn run_job_of_stopped_worker() {
    let Some(world) = start_world().await else {
        return;
    };
    let job = world.create_job("cake").await;
    let started = world.jobs.set_running(job.id, None, "chrome").await;
    started.expect("The job did not start.");
    world.start_job(job.id).await;
    world.wait_for_status(job.id, JobStatus::Completed).await;
}
