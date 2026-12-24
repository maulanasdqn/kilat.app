use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use kilat_core::domain::entity::{Job, QueueStats, ScrapeJobRequest, ScrapeJobResult};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::{
    JobQueue, JobRowSaver, ProfileSelection, ProxySelection, Result, Scraper,
};
use uuid::Uuid;

pub const PLACE_COUNT: usize = 4;

#[derive(Default)]
pub struct TestQueue {
    pub ready: Mutex<VecDeque<Uuid>>,
    pub open: Mutex<HashSet<Uuid>>,
    pub scheduled: Mutex<Vec<Uuid>>,
}

#[async_trait]
impl JobQueue for TestQueue {
    async fn enqueue(&self, job_id: Uuid, _: i16) -> Result<()> {
        self.ready.lock().unwrap().push_back(job_id);
        Ok(())
    }
    async fn schedule(&self, job_id: Uuid, _: f64, _: i16) -> Result<()> {
        self.scheduled.lock().unwrap().push(job_id);
        Ok(())
    }
    async fn dequeue(&self, _: f64) -> Result<Option<Uuid>> {
        tokio::time::sleep(Duration::from_millis(5)).await;
        let mut open = self.open.lock().unwrap();
        if open.len() >= PLACE_COUNT {
            return Ok(None);
        }
        let next = self.ready.lock().unwrap().pop_front();
        open.extend(next);
        Ok(next)
    }
    async fn ack(&self, job_id: Uuid) -> Result<()> {
        self.open.lock().unwrap().remove(&job_id);
        Ok(())
    }
    async fn move_to_dead(&self, job_id: Uuid) -> Result<()> {
        self.ack(job_id).await
    }
    async fn queue_stats(&self) -> Result<QueueStats> {
        Err(DomainError::NotFound("queue".to_string()))
    }
    async fn retry_dead(&self, _: usize) -> Result<u64> {
        Ok(0)
    }
}

pub struct TestBrowser;

#[async_trait]
impl Scraper for TestBrowser {
    async fn scrape(
        &self,
        profile: &str,
        request: &ScrapeJobRequest,
        _: Option<&str>,
    ) -> Result<ScrapeJobResult> {
        Ok(ScrapeJobResult {
            final_url: request.url.clone(),
            http_status: 200,
            html_length: 90_000,
            html: None,
            extracted: serde_json::Value::Null,
            screenshot_base64: None,
            blocked: false,
            proxy_used: None,
            profile_used: profile.to_string(),
            elapsed_ms: 1,
            attempts: 1,
        })
    }
    async fn list_profiles(&self) -> Result<Vec<String>> {
        Ok(vec!["chrome".to_string()])
    }
}

#[async_trait]
impl ProxySelection for TestBrowser {
    async fn select_proxy(&self, _: &ScrapeJobRequest) -> Result<Option<String>> {
        Ok(None)
    }
    async fn report_proxy_failure(&self, _: &str) {}
}

#[async_trait]
impl ProfileSelection for TestBrowser {
    async fn select_profile(&self, _: &ScrapeJobRequest) -> Result<String> {
        Ok("chrome".to_string())
    }
    async fn report_profile_failure(&self, _: &str) {}
}

#[async_trait]
impl JobRowSaver for TestBrowser {
    async fn save_rows(&self, _: &Job, _: &ScrapeJobResult) -> Result<()> {
        Ok(())
    }
    async fn save_failure(&self, _: &Job, _: bool) -> Result<Option<Duration>> {
        Ok(None)
    }
}

pub fn build_queue() -> Arc<TestQueue> {
    Arc::new(TestQueue::default())
}
