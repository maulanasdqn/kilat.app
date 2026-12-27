use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::application::billing_service::BillingService;
use kilat_core::application::late_mail::LateLetter;
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::late_bill::LatePlan;
use kilat_core::domain::post_plan::{parse_zone, PostPlan};
use serde::Serialize;
use uuid::Uuid;

use super::billing::{get_credits, get_service};
use super::payer::Payer;
use crate::http::brand_room::find_first_brand;
use crate::http::error::ApiResult;
use crate::http::AppState;

const PAYMENT_PAGE: &str = "/settings/credits/payment";
const TURN_SECONDS: u64 = 600;

#[derive(Serialize, utoipa::ToSchema)]
pub struct LateBillView {
    pub plan: PlanKind,
    pub cents: i64,
    pub currency: String,
    pub card_end: Option<String>,
    pub tried_at: DateTime<Utc>,
    pub next_try_at: Option<DateTime<Utc>>,
    pub stops_at: DateTime<Utc>,
    pub credits_left: i64,
    pub new_credits: i64,
    pub url: Option<String>,
}

#[utoipa::path(get, path = "/api/v1/credits/late-bill", tag = "Plans",
    responses((status = 200, body = Option<LateBillView>)))]
pub async fn find_late_bill(
    payer: Payer,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Option<LateBillView>>> {
    let (credits, service) = (get_credits(&state)?, get_service(&state)?);
    let found = service.load_late_bill(payer.workspace_id).await?;
    let Some((late, bill)) = found else {
        return Ok(Json(None));
    };
    let book = credits.load_book(payer.workspace_id).await?;
    let plan = late.subscription.plan;
    let offer = service.prices.get_offer(plan);
    Ok(Json(Some(LateBillView {
        plan,
        cents: bill.cents,
        currency: bill.currency,
        card_end: late.subscription.card_end,
        tried_at: bill.created_at,
        next_try_at: bill.next_try_at,
        stops_at: late.stops_at,
        credits_left: book.count_left(Utc::now()),
        new_credits: offer.map_or(0, |offer| offer.credits),
        url: bill.url,
    })))
}

#[utoipa::path(post, path = "/api/v1/credits/late-bill", tag = "Plans",
    responses((status = 204), (status = 402, description = "The bank refused the card")))]
pub async fn pay_late_bill(
    payer: Payer,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let service = get_service(&state)?;
    service.pay_late_bill(payer.workspace_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(post, path = "/api/v1/credits/card", tag = "Plans",
    responses((status = 204), (status = 402, description = "The bank refused the new card")))]
pub async fn save_new_card(
    payer: Payer,
    State(state): State<Arc<AppState>>,
) -> ApiResult<StatusCode> {
    let service = get_service(&state)?;
    service.save_new_card(payer.workspace_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn load_post_plans(state: &AppState, brands: &[Uuid]) -> Result<Vec<PostPlan>, DomainError> {
    let Some(service) = &state.marketing.posts.service else {
        return Ok(Vec::new());
    };
    let mut plans = Vec::new();
    for id in brands {
        let posts = service.posts.list_planned(*id).await?;
        plans.extend(posts.into_iter().filter_map(|post| post.plan));
    }
    Ok(plans)
}

struct LateBrands {
    name: String,
    zone: Tz,
    plans: Vec<PostPlan>,
}

async fn load_late_brands(state: &AppState, workspace_id: Uuid) -> Result<LateBrands, DomainError> {
    let brands = state.accounts.brands.list_account_brands(workspace_id);
    let brands = brands.await?;
    let first = find_first_brand(state, workspace_id).await?;
    let first = state.marketing.brands.find_brand(first).await?;
    let zone = first.time_zone.as_deref().map(parse_zone).transpose()?;
    let name = first.details.name;
    Ok(LateBrands {
        name: if brands.len() > 1 {
            String::new()
        } else {
            name
        },
        zone: zone.unwrap_or_default(),
        plans: load_post_plans(state, &brands).await?,
    })
}

async fn send_late_mail(
    state: &AppState,
    (service, plan): (&BillingService, LatePlan),
    now: DateTime<Utc>,
) -> Result<(), DomainError> {
    let Some(turn) = plan.find_turn(now) else {
        return Ok(());
    };
    let (key, workspace_id) = (plan.build_mail_key(turn), plan.workspace_id);
    let slots = &state.marketing.brand_state.searches;
    if slots.count_slots(&key).await? > 0 {
        return Ok(());
    }
    let Some((plan, bill)) = service.load_late_bill(workspace_id).await? else {
        return Ok(());
    };
    let brands = load_late_brands(state, workspace_id).await?;
    let link = state.accounts.service.build_page_link(PAYMENT_PAGE);
    let people = state.accounts.mails.list_bill_readers(workspace_id);
    let people = people.await?;
    if people.is_empty() || !slots.try_take_slot(&key, 1).await? {
        return Ok(());
    }
    for person in people {
        let letter = LateLetter {
            to: &person.email,
            link: &link,
            zone: brands.zone,
            brand: &brands.name,
            plans: &brands.plans,
        };
        let mail = letter.build_mail((&plan, &bill), (turn, now));
        state.accounts.service.send_mail(&mail).await?;
    }
    Ok(())
}

pub async fn send_late_mails(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let service = get_service(state)?;
    for plan in service.list_late_plans().await? {
        let id = plan.workspace_id;
        if let Err(error) = send_late_mail(state, (service, plan), now).await {
            tracing::error!(%id, %error, "An email about a payment was not sent.");
        }
    }
    Ok(())
}

pub async fn run_late_mails(state: &AppState) {
    if !state.accounts.has_mail || get_service(state).is_err() {
        return;
    }
    let mut timer = tokio::time::interval(std::time::Duration::from_secs(TURN_SECONDS));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = send_late_mails(state, Utc::now()).await {
            tracing::error!(%error, "The emails about payments did not start.");
        }
    }
}
