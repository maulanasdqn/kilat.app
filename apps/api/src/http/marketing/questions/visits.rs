use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::buyer_question::sort_questions;
use serde::Serialize;

use super::own::remove_hidden;
use crate::http::access::CatalogReader;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct WaitingQuestions {
    pub count: usize,
}

#[utoipa::path(get, path = "/api/v1/questions/waiting", tag = "Marketing", security(("api_key" = [])),
    responses((status = 200, body = WaitingQuestions,
                  description = "The questions of a brand that nobody saw yet"),
              (status = 503, description = "The server has no source of questions")))]
pub async fn count_waiting_questions(
    reader: CatalogReader,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<WaitingQuestions>> {
    let questions = &state.marketing.questions.find_service()?.questions;
    let workspace_id = reader.0.workspace_id;
    if questions.has_visit(workspace_id).await? {
        return Ok(Json(WaitingQuestions::default()));
    }
    let brand = state.marketing.brands.find_watched(workspace_id).await?;
    let topics = brand.list_question_topics();
    let looks = questions.list_looks(&topics).await?;
    let now = Utc::now();
    if looks.iter().any(|look| look.is_running(now)) {
        return Ok(Json(WaitingQuestions::default()));
    }
    let mut found = questions.list_questions(&topics).await?;
    remove_hidden(&state, (workspace_id, &mut found)).await?;
    sort_questions(&mut found);
    Ok(Json(WaitingQuestions { count: found.len() }))
}
