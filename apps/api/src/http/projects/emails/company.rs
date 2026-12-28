use kilat_core::domain::card_email::{EmailStart, MOST_FIRST_EMAILS};
use kilat_core::domain::company_place::CompanyPlace;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::project::{Project, ProjectTemplate};
use kilat_core::domain::project_card::ProjectCard;
use uuid::Uuid;

use super::super::cards::find_card;
use super::super::{find_project, get_repository};
use super::view::find_email_price;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const CLOSED: &str = "kilat cannot write emails yet.";
const SALES_ONLY: &str = "Only an issue of a sales project has emails.";
const MISSING_ADDRESS: &str = "Add an email address to this company first.";
const MISSING_POSTAL: &str = "Add the postal address of your brand first.";
pub const ABROAD: &str = "For now, kilat writes only to companies in the US.";
const SAID_NO: &str = "They said no. kilat writes no more emails for them.";
const EMAILED: &str = "You emailed this address before.";
pub const LAST_EMAIL: &str = "You emailed them 3 times. kilat writes no more emails for them.";
pub const EARLY_EMAIL: &str =
    "kilat writes the next email on the day of the follow-up, when they did not reply.";
pub const LAST_WRITE: &str = "kilat wrote this email 5 times. Change the words yourself now.";
pub const MISSING_WEBSITE: &str = "Write their website first, or say that they have no website.";
pub const MISSING_EMAIL: &str = "This company has no email to send.";

pub fn build_bad<T>(text: &str) -> Result<T, DomainError> {
    Err(DomainError::InvalidInput(text.to_string()))
}

pub async fn find_company(
    state: &AppState,
    member: &WorkspaceMember,
    (id, card): (Uuid, Uuid),
) -> ApiResult<(Project, ProjectCard)> {
    let project = find_project(state, (member, id)).await?;
    let card = find_card(state, (id, card)).await?;
    if project.template != ProjectTemplate::Sales {
        return Ok(build_bad(SALES_ONLY)?);
    }
    if card.fields.email.is_empty() {
        return Ok(build_bad(MISSING_ADDRESS)?);
    }
    Ok((project, card))
}

pub async fn validate_company(
    state: &AppState,
    (member, card): (&WorkspaceMember, &ProjectCard),
    turn: i64,
) -> Result<(), DomainError> {
    if find_email_price(state).is_none() {
        return Err(DomainError::NotConfigured(CLOSED.to_string()));
    }
    let (repository, address) = (get_repository(state), &card.fields.email);
    let book = repository.load_address(member.workspace_id, address);
    let book = book.await?;
    if book.has_no {
        return build_bad(SAID_NO);
    }
    if turn == 1 && book.sent_count > 0 {
        return build_bad(EMAILED);
    }
    if CompanyPlace::find_by_fields(&card.fields) == CompanyPlace::Other {
        return build_bad(ABROAD);
    }
    let postal = repository.find_postal_address(member.workspace_id);
    if postal.await?.is_none() {
        return build_bad(MISSING_POSTAL);
    }
    Ok(())
}

pub fn validate_start(start: EmailStart) -> Result<bool, DomainError> {
    match start {
        EmailStart::Started => Ok(true),
        EmailStart::Running => Ok(false),
        EmailStart::Closed => build_bad(EMAILED),
        EmailStart::Full => Err(DomainError::QuotaExceeded(format!(
            "You wrote {MOST_FIRST_EMAILS} first emails in 24 hours. This is the highest number. Go on tomorrow."
        ))),
    }
}
