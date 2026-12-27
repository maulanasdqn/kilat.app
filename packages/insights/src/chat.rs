use std::sync::Arc;
use std::time::Duration;

use kilat_core::domain::ai_cost::{AiCost, AiCostRepository, AiTask};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::port::Result;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};

pub const OPENROUTER_URL: &str = "https://openrouter.ai/api/v1";
pub const DEFAULT_MODEL: &str = "deepseek/deepseek-chat";
const REQUEST_TIMEOUT: Duration = Duration::from_mins(1);
const LONG_TIMEOUT: Duration = Duration::from_mins(2);
const MAX_REPLY_TOKENS: u32 = 1_000;
const LONG_REPLY_TOKENS: u32 = 2_000;

pub struct ChatConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

pub struct ChatApi {
    http: reqwest::Client,
    config: ChatConfig,
    costs: Arc<dyn AiCostRepository>,
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ReplyMessage,
}

#[derive(Deserialize)]
struct ReplyMessage {
    content: String,
}

fn find_timeout(max_tokens: u32) -> Duration {
    if max_tokens > LONG_REPLY_TOKENS {
        LONG_TIMEOUT
    } else {
        REQUEST_TIMEOUT
    }
}

fn read_cost(reply: &Value) -> Option<f64> {
    let dollars = reply["usage"]["cost"].as_f64()?;
    (dollars.is_finite() && dollars > 0.0).then_some(dollars)
}

impl ChatApi {
    pub fn new(config: ChatConfig, costs: Arc<dyn AiCostRepository>) -> Self {
        Self {
            http: reqwest::Client::new(),
            config,
            costs,
        }
    }

    pub async fn fetch_json<T: DeserializeOwned>(
        &self,
        task: AiTask,
        messages: (&str, &str),
    ) -> Result<T> {
        self.fetch_long_json(task, messages, MAX_REPLY_TOKENS).await
    }

    async fn save_reply_cost(&self, task: AiTask, reply: &Value) {
        let Some(dollars) = read_cost(reply) else {
            return;
        };
        let (costs, cost) = (self.costs.clone(), AiCost { task, dollars });
        let saved = tokio::spawn(async move { costs.save_cost(&cost).await }).await;
        if !matches!(saved, Ok(Ok(()))) {
            tracing::error!(?task, dollars, "The cost of an AI call was not saved.");
        }
    }

    pub async fn fetch_long_json<T: DeserializeOwned>(
        &self,
        task: AiTask,
        (system, user): (&str, &str),
        max_tokens: u32,
    ) -> Result<T> {
        let body = json!({
            "model": self.config.model,
            "max_tokens": max_tokens,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user },
            ],
        });
        let response = self
            .http
            .post(format!("{}/chat/completions", self.config.base_url))
            .bearer_auth(&self.config.api_key)
            .timeout(find_timeout(max_tokens))
            .json(&body)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|err| DomainError::Upstream(format!("chat request failed: {err}")))?;
        let map_error =
            |err: String| DomainError::Upstream(format!("chat reply is not valid: {err}"));
        let reply: Value = response
            .json()
            .await
            .map_err(|err| map_error(err.to_string()))?;
        self.save_reply_cost(task, &reply).await;
        let completion = serde_json::from_value(reply).map_err(|err| map_error(err.to_string()))?;
        parse_reply(&completion)
    }
}

fn parse_reply<T: DeserializeOwned>(completion: &Completion) -> Result<T> {
    let content = completion
        .choices
        .first()
        .map(|choice| choice.message.content.trim())
        .ok_or_else(|| DomainError::Upstream("chat reply has no choices".to_string()))?;
    let without_fence = content
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```");
    serde_json::from_str(without_fence)
        .map_err(|err| DomainError::Upstream(format!("chat reply has the wrong fields: {err}")))
}
