use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::late_note::{send_late_note, NoteRequest};
use super::load_member;
use crate::add_body_rules;
use crate::http::body_rules::{build_line_rule, build_long_rule, build_uuid_rule};
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LinkNoteRequest {
    pub code: String,
    pub id: Uuid,
    pub text: String,
}

add_body_rules! {
    LinkNoteRequest => object().field("code", build_line_rule()).field("id", build_uuid_rule())
        .field("text", build_long_rule());
}

#[utoipa::path(post, path = "/api/v1/yes/note", tag = "Posts", request_body = LinkNoteRequest,
    responses((status = 204, description = "The person who made the post gets the note by email. The note does not stop the post"),
              (status = 404), (status = 409, description = "No different person answered this post")))]
pub async fn send_link_note(
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<LinkNoteRequest>,
) -> ApiResult<StatusCode> {
    let member = load_member(&state, &body.code).await?;
    let wanted = ValidJson(NoteRequest { text: body.text });
    send_late_note(member, State(state), Path(body.id), wanted).await
}
