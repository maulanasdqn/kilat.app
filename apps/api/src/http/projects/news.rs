use chrono::{DateTime, Utc};
use kilat_core::domain::card_event::{CardEvent, CardStep};
use kilat_core::domain::card_news::{CardNews, NewsKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project_card::ProjectCard;
use uuid::Uuid;

use super::get_repository;
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

fn build_news(
    (member, card): (&WorkspaceMember, &ProjectCard),
    (kind, created_at): (NewsKind, DateTime<Utc>),
) -> Option<CardNews> {
    let person_id = card.fields.person_id;
    let person_id = person_id.filter(|id| Some(*id) != member.person_id)?;
    Some(CardNews {
        kind,
        person_id,
        workspace_id: member.workspace_id,
        project_id: card.project_id,
        card_id: card.id,
        from_id: member.person_id,
        note_id: None,
        text: String::new(),
        created_at,
    })
}

async fn save_new_person(
    state: &AppState,
    (member, card): (&WorkspaceMember, &ProjectCard),
) -> Result<(), DomainError> {
    let projects = get_repository(state);
    projects.delete_card_news(card.id, None).await?;
    match build_news((member, card), (NewsKind::Given, Utc::now())) {
        Some(news) => projects.save_news(&news).await,
        None => Ok(()),
    }
}

pub async fn save_person_news(
    state: &AppState,
    pair: (&WorkspaceMember, &ProjectCard),
    old_id: Option<Uuid>,
) {
    let card = pair.1;
    if card.fields.person_id == old_id {
        return;
    }
    if let Err(error) = save_new_person(state, pair).await {
        tracing::error!(id = %card.id, %error, "The news of a card was not saved.");
    }
}

pub async fn save_note_news(
    state: &AppState,
    pair: (&WorkspaceMember, &ProjectCard),
    event: &CardEvent,
) {
    let CardStep::Note { text } = &event.step else {
        return;
    };
    let Some(news) = build_news(pair, (NewsKind::Note, event.created_at)) else {
        return;
    };
    let news = CardNews {
        note_id: Some(event.id),
        text: text.clone(),
        ..news
    };
    if let Err(error) = get_repository(state).save_news(&news).await {
        tracing::error!(id = %event.id, %error, "The news of a note was not saved.");
    }
}
