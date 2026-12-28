use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use kilat_core::domain::card_email::{
    find_follow_day, AddressBook, CardEmail, EmailReason, EmailState,
};
use kilat_core::domain::company_place::CompanyPlace;
use kilat_core::domain::email_words::{build_email_end, EmailWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::next_email::find_next_turn;
use kilat_core::domain::project::Project;
use kilat_core::domain::project_card::ProjectCard;
use serde::Serialize;

use super::{get_repository, list_people};
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

pub type CompanyCard<'a> = (&'a Project, &'a ProjectCard);

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailView {
    pub state: EmailState,
    pub turn: i64,
    pub address: String,
    #[serde(flatten)]
    pub words: EmailWords,
    pub own_words: Option<EmailWords>,
    pub reasons: Vec<EmailReason>,
    pub writer: Option<String>,
    pub problem: Option<String>,
    pub can_write_again: bool,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailDesk {
    pub email: Option<EmailView>,
    pub next_turn: Option<i64>,
    pub website: Option<String>,
    pub must_ask_website: bool,
    pub postal_address: Option<String>,
    pub end: Option<String>,
    pub price: Option<i64>,
    pub follow_day: NaiveDate,
    pub is_abroad: bool,
    #[serde(flatten)]
    #[schema(inline)]
    pub address: AddressBook,
}

pub fn find_email_price(state: &AppState) -> Option<i64> {
    let setup = &state.marketing.posts;
    setup.service.as_ref()?;
    setup.email_price
}

pub async fn find_shown_email(
    state: &AppState,
    card: &ProjectCard,
) -> Result<Option<CardEmail>, DomainError> {
    let pair = (card.id, card.fields.email.as_str());
    let email = get_repository(state).find_email(pair).await?;
    Ok(email.map(|email| email.build_shown(Utc::now())))
}

async fn build_email_view(
    state: &AppState,
    member: &WorkspaceMember,
    email: CardEmail,
) -> Result<EmailView, DomainError> {
    let people = list_people(state, member.workspace_id).await?;
    let mut people = people.into_iter();
    let writer = people.find(|person| Some(person.id) == email.writer_id);
    Ok(EmailView {
        can_write_again: email.can_write_again(),
        writer: writer.map(|person| person.email),
        state: email.state,
        turn: email.turn,
        address: email.address,
        own_words: email.own_words.filter(|words| *words != email.words),
        words: email.words,
        reasons: email.reasons,
        problem: email.problem,
        sent_at: email.sent_at,
    })
}

pub async fn load_desk(
    state: &AppState,
    member: &WorkspaceMember,
    ((project, card), zone): (CompanyCard<'_>, Tz),
) -> Result<EmailDesk, DomainError> {
    let repository = get_repository(state);
    let (workspace_id, address) = (member.workspace_id, &card.fields.email);
    let today = Utc::now().with_timezone(&zone).date_naive();
    let price = find_email_price(state);
    let book = repository.load_address(workspace_id, address).await?;
    let email = find_shown_email(state, card).await?;
    let next_turn = find_next_turn((project, card), email.as_ref(), today);
    let can_start = price.is_some() && !book.has_no;
    let next_turn = next_turn.filter(|turn| can_start && (*turn > 1 || book.sent_count == 0));
    let is_read = email
        .as_ref()
        .is_some_and(|email| email.site_text.is_some());
    let must_ask_website = next_turn == Some(1) && !is_read && card.fields.has_open_website();
    let email = match email {
        Some(email) => Some(build_email_view(state, member, email).await?),
        None => None,
    };
    let postal_address = repository.find_postal_address(workspace_id).await?;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let build_end = |address: &str| build_email_end(&brand.details.name, address);
    Ok(EmailDesk {
        email,
        website: card.fields.find_website(),
        must_ask_website,
        end: postal_address.as_deref().map(build_end),
        postal_address,
        price,
        next_turn,
        follow_day: find_follow_day(today),
        is_abroad: CompanyPlace::find_by_fields(&card.fields) == CompanyPlace::Other,
        address: book,
    })
}
