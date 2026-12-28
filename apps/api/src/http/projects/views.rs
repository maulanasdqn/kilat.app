use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::put;
use axum::Router;
use kilat_core::domain::project_view::ProjectView;
use serde::Deserialize;
use uuid::Uuid;

use super::{find_project, get_repository};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct ViewChoice {
    pub view: ProjectView,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new().route("/projects/{id}/view", put(save_view))
}

pub(super) async fn find_view(
    state: &AppState,
    (member, id): (&WorkspaceMember, Uuid),
) -> ApiResult<ProjectView> {
    match member.person_id {
        Some(person_id) => Ok(get_repository(state).find_view(id, person_id).await?),
        None => Ok(ProjectView::default()),
    }
}

#[utoipa::path(put, path = "/api/v1/projects/{id}/view", tag = "Projects",
    security(("api_key" = [])), params(("id" = Uuid, Path, description = "Project ID")),
    request_body = ViewChoice,
    responses((status = 204, description = "kilat opens this project in this view for you. An API key has no saved view"),
              (status = 404, description = "Not found")))]
pub async fn save_view(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<ViewChoice>,
) -> ApiResult<StatusCode> {
    find_project(&state, (&member, id)).await?;
    if let Some(person_id) = member.person_id {
        let saved = get_repository(&state).save_view((id, person_id), body.view);
        saved.await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
