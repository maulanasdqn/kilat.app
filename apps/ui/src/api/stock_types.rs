use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StockStep {
    Open,
    Wait,
    Anyway,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct StockStop {
    pub step: StockStep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StockChoice {
    Wait,
    Anyway,
}

impl Post {
    fn is_stock_step(&self, step: StockStep) -> bool {
        self.stock_stop.is_some_and(|stop| stop.step == step)
    }

    pub fn is_stock_stopped(&self) -> bool {
        self.plan.is_some() && self.is_stock_step(StockStep::Open)
    }

    pub fn is_stock_waiting(&self) -> bool {
        self.plan.is_none() && self.is_stock_step(StockStep::Wait)
    }

    pub fn is_stock_back(&self) -> bool {
        self.plan.is_none() && self.is_stock_step(StockStep::Back)
    }

    pub fn is_stopped(&self) -> bool {
        self.has_open_claim() || self.is_stock_stopped()
    }
}

pub async fn save_stock_choice(id: &str, choice: StockChoice) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/stock"), &json!({ "choice": choice })).await
}
