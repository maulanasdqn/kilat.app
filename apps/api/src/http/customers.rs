use std::sync::Arc;

use axum::extract::{FromRequestParts, Query, State};
use axum::http::request::Parts;
use axum::routing::get;
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use kilat_core::domain::customer::{
    count_steps, find_biggest_loss, CustomerStep, NewAccount, OwnTeam, StepCount,
};
use kilat_core::domain::customer_month::CustomerMonth;
use kilat_core::domain::error::DomainError;
use serde::{Deserialize, Serialize};

use super::auth::AdminAuth;
use super::error::{ApiError, ApiResult};
use super::AppState;

const MISSING: &str = "This page is not here.";
const EARLY: &str = "This month did not start.";
const TRIAL_DAYS: i64 = 14;
const SMALLEST_GROUP: usize = 10;
const MONTHS_BACK: usize = 3;

pub struct TeamOnly;

impl FromRequestParts<Arc<AppState>> for TeamOnly {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        match AdminAuth::from_request_parts(parts, state).await {
            Ok(_) => Ok(Self),
            Err(ApiError(DomainError::Unauthorized | DomainError::Forbidden(_))) => {
                Err(DomainError::NotFound(MISSING.to_string()).into())
            }
            Err(error) => Err(error),
        }
    }
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct MonthQuery {
    pub month: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CustomerView {
    pub month: String,
    pub previous: Option<String>,
    pub next: Option<String>,
    pub has_open_trials: bool,
    pub steps: Vec<StepCount>,
    pub loss: Option<StepCount>,
    pub plans: usize,
    pub plan_cents: i64,
    pub currency: String,
    pub posts: i64,
    pub ai_dollars: Option<f64>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LostCustomer {
    pub email: Option<String>,
    pub step: CustomerStep,
    pub seen_at: Option<DateTime<Utc>>,
}

pub fn build_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/admin/customers", get(get_customers))
        .route("/admin/customers/lost", get(list_lost_customers))
}

fn build_team(state: &AppState) -> OwnTeam {
    let accounts = &state.accounts;
    OwnTeam {
        emails: accounts.team_emails.iter().cloned().collect(),
        catalog_id: accounts.catalog_id,
    }
}

async fn load_accounts(
    state: &AppState,
    month: CustomerMonth,
) -> Result<Vec<NewAccount>, DomainError> {
    let customers = &state.accounts.customers;
    let team = build_team(state);
    customers.list_new_accounts(&team, month.get_span()).await
}

fn has_open_trial(state: &AppState, accounts: &[NewAccount], now: DateTime<Utc>) -> bool {
    let credits = state.marketing.credits.as_ref();
    let days = credits.map_or(TRIAL_DAYS, |credits| credits.rules.trial_days);
    accounts
        .iter()
        .any(|account| account.is_in_trial(days, now))
}

async fn find_month(
    state: &AppState,
    (wanted, first): (Option<&str>, CustomerMonth),
    now: DateTime<Utc>,
) -> Result<CustomerMonth, DomainError> {
    let current = CustomerMonth::build(now);
    if let Some(text) = wanted {
        let month = CustomerMonth::read(text)?;
        let has_started = month <= current;
        return has_started
            .then_some(month)
            .ok_or_else(|| DomainError::InvalidInput(EARLY.to_string()));
    }
    let mut month = current;
    for _ in 0..MONTHS_BACK {
        if month <= first {
            return Ok(month);
        }
        month = month.find_previous();
        if !has_open_trial(state, &load_accounts(state, month).await?, now) {
            return Ok(month);
        }
    }
    Ok(month)
}

async fn count_plan_money(
    state: &AppState,
    time: DateTime<Utc>,
) -> Result<(usize, i64, String), DomainError> {
    let billing = state.marketing.credits.as_ref();
    let Some(billing) = billing.and_then(|credits| credits.billing.as_ref()) else {
        return Ok((0, 0, "usd".to_string()));
    };
    let customers = &state.accounts.customers;
    let mut plans = customers.list_customer_plans(&build_team(state)).await?;
    plans.retain(|plan| plan.is_open_at(time));
    let offers = plans
        .iter()
        .filter_map(|row| billing.prices.get_offer(row.plan));
    let cents = offers.map(|offer| offer.cents).sum();
    Ok((plans.len(), cents, billing.prices.currency.clone()))
}

fn find_shown_loss(steps: &[StepCount]) -> Option<StepCount> {
    let is_shown = steps.first().is_some_and(|row| row.count >= SMALLEST_GROUP);
    is_shown.then(|| find_biggest_loss(steps)).flatten()
}

#[utoipa::path(get, path = "/api/v1/admin/customers", tag = "Admin", security(("api_key" = [])),
    params(MonthQuery), responses((status = 200, body = CustomerView), (status = 400),
        (status = 404, description = "The person is not in our team")))]
pub async fn get_customers(
    _team: TeamOnly,
    State(state): State<Arc<AppState>>,
    Query(query): Query<MonthQuery>,
) -> ApiResult<Json<CustomerView>> {
    let now = Utc::now();
    let customers = &state.accounts.customers;
    let team = build_team(&state);
    let first = customers.find_first_account(&team).await?;
    let first = CustomerMonth::build(first.unwrap_or(now));
    let month = find_month(&state, (query.month.as_deref(), first), now).await?;
    let accounts = load_accounts(&state, month).await?;
    let steps = count_steps(&accounts);
    let (_, end) = month.get_span();
    let work = customers.load_month_work(&team, month.get_span()).await?;
    let (plans, plan_cents, currency) = count_plan_money(&state, end.min(now)).await?;
    Ok(Json(CustomerView {
        previous: (month > first).then(|| month.find_previous().to_string()),
        next: (end <= now).then(|| month.find_next().to_string()),
        month: month.to_string(),
        has_open_trials: has_open_trial(&state, &accounts, now),
        loss: find_shown_loss(&steps),
        steps,
        plans,
        plan_cents,
        currency,
        posts: work.posts,
        ai_dollars: work.ai_dollars,
    }))
}

#[utoipa::path(get, path = "/api/v1/admin/customers/lost", tag = "Admin",
    security(("api_key" = [])), params(MonthQuery),
    responses((status = 200, body = Vec<LostCustomer>), (status = 400),
        (status = 404, description = "The person is not in our team")))]
pub async fn list_lost_customers(
    _team: TeamOnly,
    State(state): State<Arc<AppState>>,
    Query(query): Query<MonthQuery>,
) -> ApiResult<Json<Vec<LostCustomer>>> {
    let month = query.month.as_deref().unwrap_or_default();
    let mut accounts = load_accounts(&state, CustomerMonth::read(month)?).await?;
    let loss = find_shown_loss(&count_steps(&accounts));
    accounts.retain(|account| loss.is_some_and(|loss| loss.step == account.find_last_step()));
    accounts.sort_by_key(|account| std::cmp::Reverse(account.seen_at));
    let rows = accounts.into_iter().map(|account| LostCustomer {
        step: account.find_last_step(),
        email: account.email,
        seen_at: account.seen_at,
    });
    Ok(Json(rows.collect()))
}
