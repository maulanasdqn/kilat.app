use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, ProjectTemplate};
use kilat_core::domain::project_card::MOST_SMALLER;
use uuid::Uuid;

use super::cards::find_card;
use super::get_repository;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub(super) async fn validate_main(
    state: &AppState,
    (project, main_id): (&Project, Uuid),
) -> ApiResult<()> {
    let main = find_card(state, (project.id, main_id)).await?;
    if project.template == ProjectTemplate::Sales {
        let text = "A company has no smaller issues.";
        return Err(DomainError::InvalidInput(text.to_string()).into());
    }
    if main.main_id.is_some() {
        let text = "A smaller issue cannot have its own smaller issues.";
        return Err(DomainError::InvalidInput(text.to_string()).into());
    }
    let cards = get_repository(state).list_cards(project.id).await?;
    let smaller = cards.iter().filter(|card| card.main_id == Some(main_id));
    if smaller.count() >= MOST_SMALLER {
        let text = format!("An issue has up to {MOST_SMALLER} smaller issues.");
        return Err(DomainError::InvalidInput(text).into());
    }
    Ok(())
}
