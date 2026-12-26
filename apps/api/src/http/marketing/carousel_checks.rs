use kilat_core::domain::card_color::{list_card_colors, CardColor};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use uuid::Uuid;

use crate::http::AppState;

const IS_ARTICLE: &str = "Make this from your post, not from the article.";
const POST_OPEN: &str = "Check the sentences of your post first.";

pub async fn load_look(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<(String, Vec<CardColor>), DomainError> {
    let details = state
        .marketing
        .brands
        .find_brand(workspace_id)
        .await?
        .details;
    Ok((details.name, list_card_colors(&details.colors)))
}

pub fn validate_card_source(post: &Post) -> Result<(), DomainError> {
    if post.article.is_some() {
        return Err(DomainError::InvalidInput(IS_ARTICLE.to_string()));
    }
    let is_open = post.words.is_empty() || !post.claims.is_empty();
    let error = || DomainError::InvalidInput(POST_OPEN.to_string());
    (!is_open).then_some(()).ok_or_else(error)
}
