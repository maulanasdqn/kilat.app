use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_match::LeftOut;
use kilat_core::domain::left_out::{join_card_texts, WordLine};
use kilat_core::domain::post::Post;
use kilat_core::domain::post_port::{PostFacts, WriteRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zod_rs::prelude::*;

use super::super::post_checks::find_ready_post;
use super::{build_view, find_open_post, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::build_name_list;
use crate::http::error::ApiResult;
use crate::http::valid_json::ValidJson;
use crate::http::AppState;

const LINE_CHANGES: i64 = 10;
const LINE_CLEAR: &str = "This post has no word that you leave out.";
const LINES_USED: &str =
    "kilat changed this line many times. Tap the words to change them yourself.";

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeftWords {
    pub words: Vec<String>,
    pub lines: Vec<WordLine>,
    pub pictures: Vec<LeftPicture>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct LeftPicture {
    pub place: usize,
    pub words: Vec<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct KeptRequest {
    pub words: Vec<String>,
}

add_body_rules! {
    KeptRequest => object().field("words", build_name_list());
}

async fn load_left_out(state: &AppState, id: Uuid) -> Result<(String, Vec<String>), DomainError> {
    let details = state.marketing.brands.find_brand(id).await?.details;
    Ok((details.name, details.left_out))
}

async fn build_check(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
) -> Result<WriteRequest, DomainError> {
    let (brand, left_out) = load_left_out(state, workspace_id).await?;
    Ok(WriteRequest {
        facts: PostFacts {
            brand,
            product: post.product.title.clone(),
            words_of_the_owner: post.idea.clone(),
            ..PostFacts::default()
        },
        question: post.theme.clone().filter(|_| post.question_id.is_some()),
        left_out: post.list_open_parts(&left_out),
        language: post.language.clone(),
        ..WriteRequest::default()
    })
}

impl LeftWords {
    fn build(request: &WriteRequest, post: &Post) -> Self {
        let words = request.find_wrong_words(&post.words);
        let pictures = post.list_cards().iter().enumerate().map(|(place, card)| {
            let text = join_card_texts(std::slice::from_ref(card));
            let words = request.find_left_out(&text);
            LeftPicture { place, words }
        });
        Self {
            lines: post
                .words
                .list_left_lines(LeftOut::build(&words, &post.language)),
            pictures: pictures.filter(|left| !left.words.is_empty()).collect(),
            words,
        }
    }

    fn has_word(&self, word: &String) -> bool {
        let mut pictures = self.pictures.iter();
        self.words.contains(word) || pictures.any(|left| left.words.contains(word))
    }
}

pub async fn build_with_own(
    state: &AppState,
    workspace_id: Uuid,
    (post, texts): (Post, (&str, &str)),
) -> Result<Post, DomainError> {
    let (_, left_out) = load_left_out(state, workspace_id).await?;
    Ok(post.build_with_own(texts, &left_out))
}

pub async fn validate_line(
    state: &AppState,
    (workspace_id, post): (Uuid, &Post),
) -> Result<(), DomainError> {
    let request = build_check(state, (workspace_id, post)).await?;
    if request.find_wrong_words(&post.words).is_empty() {
        return Err(DomainError::InvalidInput(LINE_CLEAR.to_string()));
    }
    let slots = &state.marketing.brand_state.searches;
    let key = format!("post_lines:{}", post.id);
    if slots.try_take_slot(&key, LINE_CHANGES).await? {
        return Ok(());
    }
    Err(DomainError::QuotaExceeded(LINES_USED.to_string()))
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/left-words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")),
    responses((status = 200, body = LeftWords,
                  description = "The words of the post that the brand leaves out, and the lines and pictures that have them. A word that a person wrote or accepted is not here"),
              (status = 404, description = "Not found")))]
pub async fn list_left_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<LeftWords>> {
    let post = find_open_post(&state, &member, id).await?;
    let request = build_check(&state, (member.workspace_id, &post)).await?;
    Ok(Json(LeftWords::build(&request, &post)))
}

#[utoipa::path(post, path = "/api/v1/posts/{id}/left-words", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = KeptRequest,
    responses((status = 200, body = PostView, description = "This post can have these words"),
              (status = 404, description = "Not found")))]
pub async fn accept_left_words(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<KeptRequest>,
) -> ApiResult<Json<PostView>> {
    let post = find_ready_post(&state, &member, id).await?;
    let request = build_check(&state, (member.workspace_id, &post)).await?;
    let left = LeftWords::build(&request, &post);
    let words = body.words.into_iter().filter(|word| left.has_word(word));
    let post = post.build_with_kept(words.collect());
    let posts = &state.marketing.posts.find_service()?.posts;
    posts.save_post(&post).await?;
    Ok(Json(build_view(&state, post)))
}
