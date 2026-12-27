use chrono::{DateTime, Duration, Utc};
use kilat_core::application::ask_mail::{AskLetter, AskReason, OfferLine};
use kilat_core::domain::account::Person;
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_ask::PlanAsk;
use kilat_core::domain::post::PostProduct;

use super::billing::get_credits;
use super::credits::PlanView;
use super::plan_asks::can_read;
use super::post_create::{find_product, PostRequest};
use super::write_stop::is_credit_empty;
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

const TURN_SECONDS: u64 = 60;
const OPEN_DAYS: i64 = 60;

pub fn find_reason(plan: &PlanView) -> AskReason {
    match (plan.is_over, plan.plan) {
        (true, PlanKind::Trial) => AskReason::TrialOver,
        (true, _) => AskReason::PlanOver,
        (false, plan) => AskReason::Credits(plan),
    }
}

fn find_next_plan(reason: AskReason) -> Option<PlanKind> {
    match reason {
        AskReason::Credits(PlanKind::Pro) => None,
        AskReason::Credits(PlanKind::Starter) => Some(PlanKind::Pro),
        _ => Some(PlanKind::Starter),
    }
}

fn format_product(product: &PostProduct) -> String {
    match product.format_shown_price() {
        Some(price) => format!("{}, {price}", product.title),
        None => product.title.clone(),
    }
}

async fn find_product_line(
    state: &AppState,
    member: &WorkspaceMember,
    body: &PostRequest,
) -> Option<String> {
    let has_product = body.product_id.is_some() || body.product_text.is_some();
    let reader = member.build_reader().ok().filter(|_| has_product)?;
    let found = find_product(state, reader, (body, &[])).await;
    let found = found.ok().filter(PostProduct::is_known);
    found.map(|product| format_product(&product))
}

pub async fn send_ask_mail(
    state: &AppState,
    (member, ask): (&WorkspaceMember, &PlanAsk),
    (body, owners): (&PostRequest, &[Person]),
) -> Result<(), DomainError> {
    let credits = get_credits(state)?;
    let reason = find_reason(&credits.load_view(ask.workspace_id).await?);
    let prices = credits.billing.as_ref().map(|billing| &billing.prices);
    let next = prices.zip(find_next_plan(reason));
    let offer = next.and_then(|(prices, plan)| Some((prices.get_offer(plan)?, prices)));
    let offer = offer.map(|(offer, prices)| OfferLine {
        offer,
        currency: &prices.currency,
        post_credits: credits.rules.post,
    });
    let brand = state.marketing.brands.find_brand(ask.workspace_id).await?;
    let product = find_product_line(state, member, body).await;
    let asker = state.accounts.mails.find_mail_person(ask.person_id).await?;
    let asker = asker.ok_or(DomainError::Unauthorized)?;
    let letter = AskLetter {
        site_url: &credits.site_url,
        brand: &brand.details.name,
        idea: ask.idea.as_deref(),
        product: product.as_deref(),
    };
    for owner in owners.iter().filter(|owner| can_read(owner)) {
        let mail = letter.build_ask_mail((&owner.email, &asker.email), (reason, offer.as_ref()));
        state.accounts.service.send_mail(&mail).await?;
    }
    Ok(())
}

async fn send_open_mail(state: &AppState, ask: &PlanAsk) -> Result<(), DomainError> {
    let credits = get_credits(state)?;
    let plan = credits.load_view(ask.workspace_id).await?;
    if is_credit_empty(&plan) || !credits.asks.try_close_ask(ask).await? {
        return Ok(());
    }
    let person = state.accounts.mails.find_mail_person(ask.person_id).await?;
    let Some(person) = person.filter(Person::is_confirmed) else {
        return Ok(());
    };
    let brand = state.marketing.brands.find_brand(ask.workspace_id).await?;
    let letter = AskLetter {
        site_url: &credits.site_url,
        brand: &brand.details.name,
        idea: ask.idea.as_deref(),
        product: None,
    };
    let mail = letter.build_open_mail(&person.email);
    state.accounts.service.send_mail(&mail).await
}

pub async fn send_open_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let since = now - Duration::days(OPEN_DAYS);
    for ask in get_credits(state)?.asks.list_open_asks(since).await? {
        if let Err(error) = send_open_mail(state, &ask).await {
            tracing::error!(id = %ask.workspace_id, %error, "An editor got no email about the plan.");
        }
    }
    Ok(())
}

pub async fn run_open_mails(state: &AppState) {
    if !state.accounts.has_mail || get_credits(state).is_err() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_open_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about new credits did not start.");
        }
    }
}
