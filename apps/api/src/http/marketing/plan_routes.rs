use std::sync::Arc;

use axum::routing::{get, post, put};
use axum::Router;
use utoipa::OpenApi;

use super::{billing, credits, own_work, plan_end, plan_offers};
use crate::http::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::credits::get_plan,
        super::plan_offers::list_offers,
        super::own_work::find_own_work,
        super::plan_end::save_trial_end,
        super::billing::create_checkout,
        super::billing::get_move,
        super::billing::save_move,
        super::billing::save_ending,
        super::billing::list_invoices,
        super::billing::open_page,
        super::billing::save_event,
    ),
    tags((name = "Plans", description = "The plan, the credits and the payment of a workspace"))
)]
pub struct PlanDoc;

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/credits", get(credits::get_plan))
        .route("/credits/offers", get(plan_offers::list_offers))
        .route("/credits/work", get(own_work::find_own_work))
        .route("/credits/trial-end", post(plan_end::save_trial_end))
        .route("/credits/checkout", post(billing::create_checkout))
        .route(
            "/credits/move",
            get(billing::get_move).post(billing::save_move),
        )
        .route("/credits/ending", put(billing::save_ending))
        .route("/credits/invoices", get(billing::list_invoices))
        .route("/credits/pages", post(billing::open_page))
        .route("/billing/events", post(billing::save_event))
}
