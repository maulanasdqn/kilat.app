use std::sync::Arc;

use axum::extract::{Query, State};
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post_waiting::{list_waiting_posts, PostTask, TaskReader, WaitingPost};
use kilat_core::domain::team::TeamPerson;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::post_plans::load_zone;
use super::post_review::rule::load_yes_rule;
use super::posts::{build_view, PostView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct WaitingQuery {
    pub time_zone: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct WaitingView {
    pub task: PostTask,
    pub name: String,
    pub post: PostView,
}

fn find_role(people: &[TeamPerson], person_id: Option<Uuid>) -> MemberRole {
    let mut people = people.iter();
    let person = people.find(|person| Some(person.id) == person_id);
    person.map_or(MemberRole::Owner, |person| person.role)
}

pub async fn load_waiting(
    state: &AppState,
    (workspace_id, person_id): (Uuid, Option<Uuid>),
    now: DateTime<Utc>,
) -> Result<Vec<WaitingPost>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let (mut rows, planned) = tokio::try_join!(
        posts.list_posts(workspace_id),
        posts.list_planned(workspace_id),
    )?;
    rows.retain(|post| post.plan.is_none());
    rows.extend(planned.into_iter().filter(|post| post.plan.is_some()));
    let rows = rows.into_iter().map(|post| post.build_current(now));
    let mut rows = list_waiting_posts(rows.collect(), now);
    if rows.iter().any(|row| row.task.has_role()) {
        let people = state.accounts.service.list_team(workspace_id).await?;
        let reader = TaskReader {
            role: find_role(&people, person_id),
            person_id,
            people: &people,
            rule: load_yes_rule(state, workspace_id).await?,
        };
        rows.retain(|row| row.is_for(&reader));
    }
    Ok(rows)
}

#[utoipa::path(get, path = "/api/v1/posts/waiting", tag = "Posts", security(("api_key" = [])),
    params(WaitingQuery),
    responses((status = 200, body = Vec<WaitingView>, description = "The posts that need the person. The nearest time is first")))]
pub async fn list_waiting(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Query(query): Query<WaitingQuery>,
) -> ApiResult<Json<Vec<WaitingView>>> {
    if let Some(zone) = query.time_zone.as_deref() {
        if let Err(error) = load_zone(&state, &member, Some(zone)).await {
            tracing::warn!(%error, "The time zone of a brand was not saved.");
        }
    }
    let owned = (member.workspace_id, member.person_id);
    let rows = load_waiting(&state, owned, Utc::now()).await?;
    let views = rows.into_iter().map(|row| WaitingView {
        task: row.task,
        name: row.post.format_name(),
        post: build_view(&state, row.post),
    });
    Ok(Json(views.collect()))
}
