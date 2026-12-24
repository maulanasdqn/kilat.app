use std::sync::Arc;

use axum::routing::get;
use axum::Router;
use utoipa::OpenApi;

use super::credits;
use crate::http::AppState;

#[derive(OpenApi)]
#[openapi(
    paths(super::credits::get_plan),
    tags((name = "Plans", description = "The plan and the credits of a workspace"))
)]
pub struct PlanDoc;

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new().route("/credits", get(credits::get_plan))
}
