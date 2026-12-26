use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::post_port::{PostFacts, WriteRequest};
use serde::Serialize;
use uuid::Uuid;

use super::find_open_post;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeftWords {
    pub words: Vec<String>,
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/left-words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = LeftWords,
                  description = "The words of the post that the brand leaves out"),
              (status = 404, description = "Not found")))]
pub async fn list_left_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<LeftWords>> {
    let post = find_open_post(&state, &member, id).await?;
    let brands = &state.marketing.brands;
    let details = brands.find_brand(member.workspace_id).await?.details;
    let request = WriteRequest {
        facts: PostFacts {
            brand: details.name,
            product: post.product.title.clone(),
            ..PostFacts::default()
        },
        left_out: details.left_out,
        ..WriteRequest::default()
    };
    let words = request.find_wrong_words(&post.words);
    Ok(Json(LeftWords { words }))
}
