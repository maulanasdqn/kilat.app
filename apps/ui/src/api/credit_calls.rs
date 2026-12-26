use serde::Deserialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::update_quiet;
use crate::api::client::ApiError;
use crate::api::credit_types::BillingPage;
use crate::api::credit_types::EndReason;
use crate::api::credit_types::Invoice;
use crate::api::credit_types::LateBill;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanMove;
use crate::api::credit_types::PlanOffers;
use crate::api::credit_types::PlanView;
use crate::api::work_types::OwnWork;

#[derive(Deserialize)]
struct PageLink {
    url: String,
}

pub async fn load_credits() -> Result<PlanView, ApiError> {
    fetch_json("/credits").await
}

pub async fn load_offers() -> Result<PlanOffers, ApiError> {
    fetch_json("/credits/offers").await
}

pub async fn load_own_work() -> Result<OwnWork, ApiError> {
    fetch_json("/credits/work").await
}

pub async fn load_new_plan() -> Result<(), ApiError> {
    send_quiet("/credits/new-plan", &json!({})).await
}

pub async fn save_trial_end() -> Result<(), ApiError> {
    send_quiet("/credits/trial-end", &json!({})).await
}

pub async fn load_late_bill() -> Result<Option<LateBill>, ApiError> {
    fetch_json("/credits/late-bill").await
}

pub async fn pay_late_bill() -> Result<(), ApiError> {
    send_quiet("/credits/late-bill", &json!({})).await
}

pub async fn save_new_card() -> Result<(), ApiError> {
    send_quiet("/credits/card", &json!({})).await
}

pub async fn load_invoices() -> Result<Vec<Invoice>, ApiError> {
    fetch_json("/credits/invoices").await
}

pub async fn load_plan_move(plan: PlanKind, is_today: bool) -> Result<PlanMove, ApiError> {
    let name = if plan == PlanKind::Pro {
        "pro"
    } else {
        "starter"
    };
    fetch_json(&format!("/credits/move?plan={name}&is_today={is_today}")).await
}

pub async fn start_checkout(plan: PlanKind, is_today: bool) -> Result<String, ApiError> {
    let body = json!({ "plan": plan, "is_today": is_today });
    let page = send_json::<_, PageLink>("/credits/checkout", &body).await?;
    Ok(page.url)
}

pub async fn start_plan_move(wanted: &PlanMove) -> Result<(), ApiError> {
    send_quiet("/credits/move", wanted).await
}

pub async fn stop_plan(reason: Option<EndReason>) -> Result<(), ApiError> {
    let body = json!({ "is_ending": true, "reason": reason });
    update_quiet("/credits/ending", &body).await
}

pub async fn restore_plan() -> Result<(), ApiError> {
    update_quiet("/credits/ending", &json!({ "is_ending": false })).await
}

pub async fn load_billing_page(page: BillingPage) -> Result<String, ApiError> {
    let body = json!({ "page": page });
    let link = send_json::<_, PageLink>("/credits/pages", &body).await?;
    Ok(link.url)
}
