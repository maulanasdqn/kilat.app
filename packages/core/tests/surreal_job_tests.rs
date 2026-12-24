use kilat_core::adapter::surreal::{SurrealConfig, SurrealJobRepository, SurrealStore};
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::job_options::{JobOptions, JobQuery};
use kilat_core::domain::job_status::JobStatus;
use kilat_core::domain::port::JobRepository;
use uuid::Uuid;

const DEFAULT_OPTIONS: JobOptions = JobOptions {
    priority: 5,
    max_retries: 2,
    scheduled_at: None,
};
const RUNNING_JOBS: JobQuery = JobQuery {
    status: Some(JobStatus::Running),
    limit: 10,
    offset: 0,
};

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    Some(
        SurrealStore::connect(&config)
            .await
            .expect("SurrealDB did not connect."),
    )
}

fn build_request() -> ScrapeJobRequest {
    serde_json::from_value(serde_json::json!({ "url": "https://example.com" }))
        .expect("The test job request did not parse.")
}

#[tokio::test]
async fn create_runs_job_lifecycle() {
    let Some(store) = connect_store().await else {
        return;
    };
    let jobs = SurrealJobRepository::new(store);
    let tenant_id = Uuid::new_v4();
    let request = build_request();
    let job = jobs
        .create(tenant_id, &request, &DEFAULT_OPTIONS)
        .await
        .expect("Could not create the job.");
    assert_eq!(job.status, JobStatus::Pending);
    jobs.set_running(job.id, None, "chrome")
        .await
        .expect("Could not set the job to running.");
    let running = jobs
        .count_running_for_tenant(tenant_id)
        .await
        .expect("Could not count the running jobs.");
    assert_eq!(running, 1);
    let listed = jobs
        .list_all(None, &RUNNING_JOBS)
        .await
        .expect("Could not list the jobs.");
    assert_eq!((listed.len(), listed[0].attempts), (1, 1));
    let total = jobs
        .count_by_tenant(tenant_id, None)
        .await
        .expect("Could not count the jobs.");
    assert_eq!(total, 1);
    jobs.delete(job.id)
        .await
        .expect("Could not delete the job.");
    let found = jobs
        .find_by_id(job.id)
        .await
        .expect("Could not find the job.");
    assert!(found.is_none());
}
