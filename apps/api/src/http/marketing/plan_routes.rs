use std::sync::Arc;

use axum::routing::{get, post, put};
use axum::Router;
use utoipa::OpenApi;

use super::{
    billing, credits, late_bills, move_page, own_work, plan_asks, plan_end, plan_offers, work_files,
};
use crate::http::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::credits::get_plan,
        super::plan_offers::list_offers,
        super::own_work::find_own_work,
        super::plan_end::save_trial_end,
        super::plan_asks::get_ask,
        super::plan_asks::save_ask,
        super::plan_asks::get_asked_idea,
        super::billing::create_checkout,
        super::billing::load_new_plan,
        super::billing::get_move,
        super::billing::save_move,
        super::billing::save_ending,
        super::billing::list_invoices,
        super::billing::open_page,
        super::late_bills::find_late_bill,
        super::late_bills::pay_late_bill,
        super::late_bills::save_new_card,
        super::billing::save_event,
        super::move_page::read_move,
        super::move_page::save_move_seen,
        super::work_files::download_work,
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
        .route(
            "/credits/ask",
            get(plan_asks::get_ask).post(plan_asks::save_ask),
        )
        .route("/credits/ask/idea", get(plan_asks::get_asked_idea))
        .route("/credits/checkout", post(billing::create_checkout))
        .route("/credits/new-plan", post(billing::load_new_plan))
        .route(
            "/credits/move",
            get(billing::get_move).post(billing::save_move),
        )
        .route("/credits/ending", put(billing::save_ending))
        .route("/credits/invoices", get(billing::list_invoices))
        .route("/credits/pages", post(billing::open_page))
        .route(
            "/credits/late-bill",
            get(late_bills::find_late_bill).post(late_bills::pay_late_bill),
        )
        .route("/credits/card", post(late_bills::save_new_card))
        .route("/billing/events", post(billing::save_event))
        .route("/move", get(move_page::read_move))
        .route("/move/seen", post(move_page::save_move_seen))
        .route("/move/work/{token}", get(work_files::download_work))
}
