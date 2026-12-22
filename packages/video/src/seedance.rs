use std::time::Duration;

use async_trait::async_trait;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing_port::VideoRendering;
use kilat_core::domain::port::Result;
use kilat_core::domain::video::{RenderRequest, RenderState};
use serde::Deserialize;
use serde_json::{json, Value};

pub const SEEDANCE_URL: &str = "https://ark.ap-southeast.bytepluses.com/api/v3";
pub const DEFAULT_MODEL: &str = "seedance-1-5-pro-251215";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const VERTICAL_RATIO: &str = "9:16";

pub struct SeedanceConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub duration_secs: u32,
    pub resolution: String,
}

pub struct SeedanceClient {
    http: reqwest::Client,
    config: SeedanceConfig,
}

#[derive(Deserialize)]
struct CreatedTask {
    id: String,
}

#[derive(Deserialize)]
struct TaskState {
    status: String,
    content: Option<TaskContent>,
    error: Option<TaskError>,
}

#[derive(Deserialize)]
struct TaskContent {
    video_url: Option<String>,
}

#[derive(Deserialize)]
struct TaskError {
    message: String,
}

impl SeedanceClient {
    pub fn new(config: SeedanceConfig) -> Self {
        Self {
            http: reqwest::Client::new(),
            config,
        }
    }

    fn build_body(&self, request: &RenderRequest) -> Value {
        let mut content = vec![json!({ "type": "text", "text": request.prompt })];
        if let Some(url) = &request.image_url {
            content.push(json!({ "type": "image_url", "image_url": { "url": url } }));
        }
        json!({
            "model": self.config.model,
            "content": content,
            "generate_audio": true,
            "ratio": VERTICAL_RATIO,
            "duration": self.config.duration_secs,
            "resolution": self.config.resolution,
            "watermark": false,
        })
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> Result<reqwest::Response> {
        request
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|err| build_error(&err))
    }
}

fn build_error(err: &reqwest::Error) -> DomainError {
    let reason = err.status().map_or_else(
        || "the connection failed".to_string(),
        |status| format!("the service returned {status}"),
    );
    DomainError::Upstream(format!("video render: {reason}"))
}

fn to_render_state(task: TaskState) -> RenderState {
    match task.status.as_str() {
        "succeeded" => task
            .content
            .and_then(|content| content.video_url)
            .map_or_else(
                || RenderState::Failed {
                    reason: "the render has no video URL".to_string(),
                },
                |video_url| RenderState::Succeeded { video_url },
            ),
        "failed" | "cancelled" | "expired" => RenderState::Failed {
            reason: task.error.map_or(task.status, |error| error.message),
        },
        _ => RenderState::Running,
    }
}

#[async_trait]
impl VideoRendering for SeedanceClient {
    async fn submit(&self, request: &RenderRequest) -> Result<String> {
        let url = format!("{}/contents/generations/tasks", self.config.base_url);
        let post = self
            .http
            .post(url)
            .bearer_auth(&self.config.api_key)
            .json(&self.build_body(request));
        let task: CreatedTask = self
            .send(post)
            .await?
            .json()
            .await
            .map_err(|err| build_error(&err))?;
        Ok(task.id)
    }

    async fn fetch_state(&self, task_id: &str) -> Result<RenderState> {
        let url = format!(
            "{}/contents/generations/tasks/{task_id}",
            self.config.base_url
        );
        let get = self.http.get(url).bearer_auth(&self.config.api_key);
        let task: TaskState = self
            .send(get)
            .await?
            .json()
            .await
            .map_err(|err| build_error(&err))?;
        Ok(to_render_state(task))
    }

    async fn fetch_file(&self, video_url: &str) -> Result<Vec<u8>> {
        let response = self.send(self.http.get(video_url)).await?;
        let bytes = response.bytes().await.map_err(|err| build_error(&err))?;
        Ok(bytes.to_vec())
    }
}
