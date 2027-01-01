use kilat_core::domain::error::DomainError;
use uuid::Uuid;

use super::topics::has_all_words;
use super::{build_view, list_own_posts, load_open_questions, QuestionView};
use crate::http::AppState;

pub async fn list_matches(
    state: &AppState,
    workspace_id: Uuid,
    (search, limit): (&str, i64),
) -> Result<Vec<QuestionView>, DomainError> {
    let mut found = load_open_questions(state, workspace_id).await?;
    found.retain(|question| has_all_words(question, search));
    found.truncate(usize::try_from(limit).unwrap_or_default());
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let posts = list_own_posts(state, workspace_id).await?;
    let views = found.into_iter();
    Ok(views.map(|question| build_view(question, &posts)).collect())
}
