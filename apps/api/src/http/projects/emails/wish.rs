use chrono::Utc;
use chrono_tz::Tz;
use kilat_core::domain::card_email::{CardEmail, MOST_EMAILS};
use kilat_core::domain::company_place::{read_website, CompanyPlace};
use kilat_core::domain::email_words::EmailWords;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::next_email::find_next_turn;
use kilat_core::domain::project::Project;
use kilat_core::domain::project_card::{CardChange, CardFields, ProjectCard};
use serde::Deserialize;
use serde_json::json;

use super::company::{
    build_bad, validate_company, ABROAD, EARLY_EMAIL, LAST_EMAIL, LAST_WRITE, MISSING_WEBSITE,
};
use super::get_repository;
use super::view::{find_shown_email, CompanyCard};
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EmailWish {
    #[serde(default)]
    pub is_in_us: bool,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub words: Option<EmailWords>,
}

type Writer<'a> = (&'a WorkspaceMember, Tz);

async fn build_next_email(
    state: &AppState,
    (member, zone): Writer<'_>,
    ((project, card), wish): (CompanyCard<'_>, &EmailWish),
) -> Result<CardEmail, DomainError> {
    let Some(old) = find_shown_email(state, card).await? else {
        return Ok(CardEmail::build((card, member.person_id), 1));
    };
    if old.sent_at.is_none() && !old.can_write_again() {
        return build_bad(LAST_WRITE);
    }
    if old.sent_at.is_none() {
        let words = wish.words.as_ref().filter(|_| old.is_open());
        let words = words.and_then(|words| words.build_own().ok());
        let old = match words {
            Some(words) => old.build_changed(words),
            None => old,
        };
        return Ok(old.build_again(member.person_id));
    }
    let today = Utc::now().with_timezone(&zone).date_naive();
    match find_next_turn((project, card), Some(&old), today) {
        Some(_) => Ok(old.build_next(member.person_id)),
        None if old.turn >= MOST_EMAILS => build_bad(LAST_EMAIL),
        None => build_bad(EARLY_EMAIL),
    }
}

async fn save_website(
    state: &AppState,
    card: ProjectCard,
    website: Option<&str>,
) -> Result<ProjectCard, DomainError> {
    let Some(website) = website.map(read_website).transpose()? else {
        return Ok(card);
    };
    if CompanyPlace::find_by_address(&website) == CompanyPlace::Other {
        return build_bad(ABROAD);
    }
    let mut change = serde_json::Map::new();
    change.insert("website".to_string(), json!(website));
    let repository = get_repository(state);
    repository.save_card(card.id, &CardChange(change)).await?;
    let fields = CardFields {
        website: Some(website),
        ..card.fields
    };
    Ok(ProjectCard { fields, ..card })
}

pub async fn build_wished_email(
    state: &AppState,
    (member, zone): Writer<'_>,
    ((project, card), wish): ((&Project, ProjectCard), &EmailWish),
) -> Result<(ProjectCard, CardEmail), DomainError> {
    let source = ((project, &card), wish);
    let email = build_next_email(state, (member, zone), source).await?;
    let card = save_website(state, card, wish.website.as_deref()).await?;
    validate_company(state, (member, &card), email.turn).await?;
    let is_same = email.website == card.fields.find_website();
    let site_text = email.site_text.filter(|_| is_same);
    if email.turn == 1 && site_text.is_none() && card.fields.has_open_website() {
        return build_bad(MISSING_WEBSITE);
    }
    let email = CardEmail {
        is_in_us: (email.is_in_us && is_same) || wish.is_in_us,
        site_text,
        ..email
    };
    Ok((card, email))
}
