use chrono::{DateTime, Utc};
use kilat_core::application::search_news::SearchNews;
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::search_wait::SearchWait;
use uuid::Uuid;

use super::super::due_phones::{find_shown_brand, send_to_person};
use super::super::word_view::{load_word, WordQuery};
use crate::http::AppState;

async fn send_news_mail(
    state: &AppState,
    (person_id, news): (Uuid, &SearchNews),
) -> Result<(), DomainError> {
    let accounts = &state.accounts;
    let person = accounts.mails.find_mail_person(person_id).await?;
    let Some(person) = person.filter(|row| accounts.has_mail && Person::is_confirmed(row)) else {
        return Ok(());
    };
    let link = accounts.service.build_page_link(&news.build_path());
    let mail = news.build_mail(&person.email, &link);
    accounts.service.send_mail(&mail).await
}

async fn send_news(
    state: &AppState,
    (wait, now): (&SearchWait, DateTime<Utc>),
) -> Result<(), DomainError> {
    let visit = wait.build_visit();
    let query = WordQuery {
        word: visit.word.clone(),
        country: visit.country.clone(),
    };
    let word = query.read()?;
    let view = load_word(state, wait.catalog_id, &word).await;
    let view = view.map_err(|error| error.0)?;
    if view.is_open() && !wait.is_old(now) {
        return Ok(());
    }
    let searches = &state.marketing.brand_state.searches;
    let is_taken = searches.try_take_wait(wait.workspace_id, &visit).await?;
    if !is_taken || !view.is_ready() || !wait.is_long(now) {
        return Ok(());
    }
    let own = state.accounts.brands.list_own_brands(wait.person_id);
    if !own.await?.contains(&wait.workspace_id) {
        return Ok(());
    }
    let place = (wait.person_id, wait.workspace_id);
    let news = SearchNews {
        brand: find_shown_brand(state, place).await?,
        ad_count: view.ad_count,
        visit,
    };
    let is_sent = send_to_person(state, (wait.person_id, &news.build_message())).await?;
    if !is_sent && wait.can_send_mail(now) {
        return send_news_mail(state, (wait.person_id, &news)).await;
    }
    Ok(())
}

pub async fn send_search_news(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let searches = &state.marketing.brand_state.searches;
    for wait in searches.list_waits().await? {
        if let Err(error) = send_news(state, (&wait, now)).await {
            tracing::error!(%error, "The message about a search was not sent.");
        }
    }
    Ok(())
}
