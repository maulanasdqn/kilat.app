use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Utc};
use kilat_core::domain::billing::{BillingStatus, Subscription};
use kilat_core::domain::credit::{PlanKind, WorkKind};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_offer::{PlanOffer, PriceList};
use serde::Serialize;
use uuid::Uuid;

use super::brand_follows::count_account_follows;
use super::credits::{find_credits, CreditSetup, PLANS_CLOSED};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const MONTH_DAYS: i64 = 30;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OfferView {
    #[serde(flatten)]
    pub offer: PlanOffer,
    pub posts: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AskedIdea {
    pub email: String,
    pub idea: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct OffersView {
    pub currency: String,
    pub offers: Vec<OfferView>,
    pub posts_made: i64,
    pub days: i64,
    pub advice: Option<PlanKind>,
    pub free_until: Option<DateTime<Utc>>,
    pub current: Option<PlanKind>,
    pub is_ending: bool,
    pub is_late: bool,
    pub last_plan: PlanKind,
    pub asked: Option<AskedIdea>,
    pub competitors: usize,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SubscriptionView {
    pub plan: PlanKind,
    pub status: BillingStatus,
    pub is_ending: bool,
    pub is_in_trial: bool,
    pub next_bill_at: DateTime<Utc>,
    pub next_bill_cents: i64,
    pub next_credits: i64,
    pub currency: String,
    pub card_end: Option<String>,
}

pub fn build_subscription_view(prices: &PriceList, row: Subscription) -> SubscriptionView {
    let offer = prices.get_offer(row.plan);
    SubscriptionView {
        plan: row.plan,
        status: row.status,
        is_ending: row.is_ending,
        is_in_trial: row.is_in_trial(),
        next_bill_at: row.ends_at,
        next_bill_cents: offer.map_or(0, |offer| offer.cents),
        next_credits: offer.map_or(0, |offer| offer.credits),
        currency: prices.currency.clone(),
        card_end: row.card_end,
    }
}

fn build_offers(prices: &PriceList, post_credits: i64) -> Vec<OfferView> {
    let offers = prices.offers.iter().map(|offer| OfferView {
        offer: offer.clone(),
        posts: offer.credits / post_credits.max(1),
    });
    offers.collect()
}

async fn find_asked_idea(
    state: &AppState,
    (credits, workspace_id): (&CreditSetup, Uuid),
) -> Result<Option<AskedIdea>, DomainError> {
    let Some(ask) = credits.asks.find_last_idea(workspace_id).await? else {
        return Ok(None);
    };
    let person = state.accounts.mails.find_mail_person(ask.person_id).await?;
    let found = person.zip(ask.idea);
    Ok(found.map(|(person, idea)| AskedIdea {
        email: person.email,
        idea,
    }))
}

#[utoipa::path(get, path = "/api/v1/credits/offers", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = OffersView), (status = 404, description = "This workspace has no plan")))]
pub async fn list_offers(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<OffersView>> {
    member.validate_owner()?;
    let credits = find_credits(&state, &member);
    let billing = credits.and_then(|own| own.billing.as_ref().map(|billing| (own, billing)));
    let (credits, billing) =
        billing.ok_or_else(|| DomainError::NotFound(PLANS_CLOSED.to_string()))?;
    let book = credits.load_book(member.workspace_id).await?;
    let (now, prices) = (Utc::now(), &billing.prices);
    let work = book.list_work(now);
    let posts = work.iter().find(|row| row.work == WorkKind::Post);
    let posts_made = posts.map_or(0, |row| row.count);
    let used = work.iter().map(|row| row.credits).sum();
    let is_paid = book.period.is_paid();
    let days = if is_paid {
        MONTH_DAYS
    } else {
        credits.rules.trial_days
    };
    let current = billing.load_open(member.workspace_id).await?;
    let (competitors, _) = count_account_follows(&state, member.workspace_id).await?;
    Ok(Json(OffersView {
        currency: prices.currency.clone(),
        offers: build_offers(prices, credits.rules.post),
        posts_made,
        days,
        advice: prices.find_advice(used, days),
        free_until: Some(book.period.ends_at).filter(|ends_at| !is_paid && *ends_at > now),
        is_ending: current.as_ref().is_some_and(|row| row.is_ending),
        is_late: current.as_ref().is_some_and(Subscription::is_late),
        last_plan: book.period.plan,
        competitors,
        asked: find_asked_idea(&state, (credits, member.workspace_id)).await?,
        current: current.map(|row| row.plan),
    }))
}
