use serde::Deserialize;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::views::paged_list::encode_query_value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CustomerStep {
    SignedUp,
    Brand,
    Post,
    Planned,
    Paid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct StepCount {
    pub step: CustomerStep,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CustomerPage {
    pub month: String,
    pub previous: Option<String>,
    pub next: Option<String>,
    pub has_open_trials: bool,
    pub steps: Vec<StepCount>,
    pub loss: Option<StepCount>,
    pub plans: i64,
    pub plan_cents: i64,
    pub currency: String,
    pub posts: i64,
    pub ai_dollars: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LostCustomer {
    pub email: Option<String>,
    pub step: CustomerStep,
    pub seen_at: Option<String>,
}

pub async fn load_customers(month: String) -> Result<CustomerPage, ApiError> {
    if month.is_empty() {
        return fetch_json("/admin/customers").await;
    }
    let month = encode_query_value(&month);
    fetch_json(&format!("/admin/customers?month={month}")).await
}

pub async fn load_lost_customers(month: String) -> Result<Vec<LostCustomer>, ApiError> {
    fetch_json(&format!("/admin/customers/lost?month={month}")).await
}
