use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use kilat_core::domain::card_email::{
    find_follow_day, AddressBook, CardEmail, EmailReason, EmailState,
};
use kilat_core::domain::company_place::{find_website, CompanyPlace};
use kilat_core::domain::email_words::{build_email_end, EmailWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project_card::ProjectCard;
use serde::Serialize;

use super::{get_repository, list_people};
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailView {
    pub state: EmailState,
    pub turn: i64,
    pub address: String,
    #[serde(flatten)]
    pub words: EmailWords,
    pub reasons: Vec<EmailReason>,
    pub writer: Option<String>,
    pub problem: Option<String>,
    pub can_write_again: bool,
    pub sent_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct EmailDesk {
    pub email: Option<EmailView>,
    pub website: Option<String>,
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
    let email = get_repository(state).find_email(card.id).await?;
    let email = email.map(|email| email.build_shown(Utc::now()));
    Ok(email.filter(|email| email.sent_at.is_some() || email.is_for(&card.fields.email)))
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
        words: email.words,
        reasons: email.reasons,
        problem: email.problem,
        sent_at: email.sent_at,
    })
}

pub async fn load_desk(
    state: &AppState,
    (member, card): (&WorkspaceMember, &ProjectCard),
    zone: Tz,
) -> Result<EmailDesk, DomainError> {
    let repository = get_repository(state);
    let (workspace_id, address) = (member.workspace_id, &card.fields.email);
    let email = match find_shown_email(state, card).await? {
        Some(email) => Some(build_email_view(state, member, email).await?),
        None => None,
    };
    let postal_address = repository.find_postal_address(workspace_id).await?;
    Ok(EmailDesk {
        email,
        website: find_website(address),
        end: postal_address.as_deref().map(build_email_end),
        postal_address,
        price: find_email_price(state),
        follow_day: find_follow_day(Utc::now().with_timezone(&zone).date_naive()),
        is_abroad: CompanyPlace::find_by_address(address) == CompanyPlace::Other,
        address: repository.load_address(workspace_id, address).await?,
    })
}
