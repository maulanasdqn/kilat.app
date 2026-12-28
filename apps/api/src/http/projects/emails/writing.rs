use std::sync::Arc;
use std::time::Duration;

use kilat_core::domain::brand_facts::FactTurn;
use kilat_core::domain::brand_site::SiteProfile;
use kilat_core::domain::card_email::{CardEmail, EmailState};
use kilat_core::domain::company_place::CompanyPlace;
use kilat_core::domain::email_words::{EmailDraft, EmailRequest, EmailWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_match::LeftOut;
use kilat_core::domain::post_port::PostFacts;
use kilat_core::domain::shop::ShopReader;
use uuid::Uuid;

use super::get_repository;
use crate::http::marketing::credits::save_work_end;
use crate::http::marketing::site_reader::{start_site_job, wait_for_site};
use crate::http::AppState;

const WRITE_TIMEOUT: Duration = Duration::from_secs(90);
const LANGUAGE: &str = "en";
const FAILED_WRITE: &str = "kilat could not write this email. Try again.";
const LAST_WORDS: &str = "Your last words are still here.";
const FAILED_CHANGE: &str = "kilat could not write it again.";

pub struct EmailWork {
    pub email: CardEmail,
    pub company: Company,
    pub use_id: Option<Uuid>,
}

pub struct Company {
    pub title: String,
    pub website: Option<String>,
}

async fn read_company(state: &AppState, reader: ShopReader, website: &str) -> Option<SiteProfile> {
    let read = async {
        let job_id = start_site_job(state, reader.catalog_id, website).await?;
        wait_for_site(state, job_id).await
    };
    let site: Result<SiteProfile, DomainError> = read.await;
    site.inspect_err(|error| tracing::warn!(%error, "The website of a company was not read."))
        .ok()
}

fn build_asking(email: CardEmail, state: EmailState) -> CardEmail {
    CardEmail { state, ..email }
}

async fn load_site(
    state: &AppState,
    reader: ShopReader,
    (email, website): (CardEmail, Option<&str>),
) -> CardEmail {
    if email.site_text.is_some() {
        return email;
    }
    let site = match website {
        Some(website) => read_company(state, reader, website).await,
        None => None,
    };
    if let (Some(website), None) = (website, &site) {
        return build_unread(email, website);
    }
    let place = CompanyPlace::find((&email.address, website), site.as_ref());
    CardEmail {
        is_in_us: email.is_in_us || place == CompanyPlace::InUs,
        site_text: Some(
            site.map(|site| site.build_public_text())
                .unwrap_or_default(),
        ),
        website: website.map(str::to_string),
        ..email
    }
}

async fn build_request(
    state: &AppState,
    workspace_id: Uuid,
    (email, company): (&CardEmail, &Company),
) -> Result<EmailRequest, DomainError> {
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let details = brand.details;
    let facts = details.build_safe_facts();
    let facts = PostFacts {
        brand: details.name.clone(),
        sells: details.offer.clone(),
        facts_of_the_brand: facts.list_lines(),
        way_to_buy: Some(facts.way_to_buy).filter(|way| !way.is_empty()),
        ..PostFacts::default()
    };
    let turn = FactTurn {
        place: 0,
        has_way: true,
    };
    Ok(EmailRequest {
        workspace_id: Some(workspace_id),
        company: company.title.clone(),
        website: company.website.clone(),
        site_text: email.site_text.clone().unwrap_or_default(),
        facts: facts.build_turn(turn, LeftOut::build(&details.left_out, LANGUAGE)),
        tone: details.tone,
        left_out: details.left_out,
        turn: email.turn,
        last_email: email.last.as_ref().map(|last| last.words.clone()),
        problems: Vec::new(),
    })
}

async fn write_draft(
    state: &AppState,
    workspace_id: Uuid,
    source: (&CardEmail, &Company),
) -> Result<EmailDraft, DomainError> {
    let request = build_request(state, workspace_id, source).await?;
    let service = state.marketing.posts.find_service()?;
    let answer = tokio::time::timeout(WRITE_TIMEOUT, service.write_email(&request)).await;
    let late = |_| DomainError::Upstream("The email took too long.".to_string());
    answer.map_err(late)?
}

fn build_old(email: CardEmail, problem: &str) -> CardEmail {
    CardEmail {
        state: EmailState::Ready,
        problem: Some(format!("{problem} {LAST_WORDS}")),
        ..email
    }
}

fn build_unwritten(email: CardEmail) -> CardEmail {
    if email.words == EmailWords::default() {
        return email.build_failed(FAILED_WRITE);
    }
    build_old(email, FAILED_CHANGE)
}

fn build_unread(email: CardEmail, website: &str) -> CardEmail {
    if email.words == EmailWords::default() {
        return build_asking(email, EmailState::Unread);
    }
    let problem = format!("kilat could not read {website}. Correct the website on the card.");
    build_old(email, &problem)
}

async fn write_whole(
    state: &AppState,
    reader: ShopReader,
    (email, company): (CardEmail, &Company),
) -> (CardEmail, bool) {
    let website = company.website.as_deref();
    let email = load_site(state, reader, (email, website)).await;
    if email.site_text.is_none() {
        return (email, false);
    }
    if !email.is_in_us {
        return (build_asking(email, EmailState::Asking), false);
    }
    match write_draft(state, reader.workspace_id, (&email, company)).await {
        Ok(draft) => {
            let ready = CardEmail {
                state: EmailState::Ready,
                words: draft.build_words(),
                reasons: draft.list_reasons(website),
                writes: email.writes + 1,
                ..email
            };
            (ready, true)
        }
        Err(error) => {
            tracing::warn!(card = %email.card_id, %error, "The email was not written.");
            (build_unwritten(email), false)
        }
    }
}

pub fn start_email_work(state: &Arc<AppState>, reader: ShopReader, work: EmailWork) {
    let state = state.clone();
    tokio::spawn(async move {
        let EmailWork {
            email,
            company,
            use_id,
        } = work;
        let source = (email, &company);
        let (email, is_done) = Box::pin(write_whole(&state, reader, source)).await;
        let saved = get_repository(&state).save_email(&email).await;
        if let Err(error) = &saved {
            tracing::error!(card = %email.card_id, %error, "The email was not saved.");
        }
        save_work_end(&state, (use_id, is_done && saved.is_ok())).await;
    });
}
