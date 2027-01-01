use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::{DateTime, Duration, Utc};
use kilat_core::application::billing_service::BillingService;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::credit::{
    CreditBook, CreditRepository, CreditRules, PlanKind, WorkCredits, WorkKind,
};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_ask::PlanAskRepository;
use serde::Serialize;
use uuid::Uuid;

use super::move_page::{find_move_visit, MoveVisit};
use super::plan_end::{find_plan_end, PlanEnd};
use super::plan_offers::{build_subscription_view, SubscriptionView};
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub const PLANS_CLOSED: &str = "This workspace has no plan.";
const TRIAL_OVER: &str = "Your trial ended. Your work is still here.";
const PLAN_OVER: &str = "Your plan ended. Your work is still here.";

pub struct CreditSetup {
    pub repository: Arc<dyn CreditRepository>,
    pub asks: Arc<dyn PlanAskRepository>,
    pub rules: CreditRules,
    pub billing: Option<Arc<BillingService>>,
    pub site_url: String,
    pub trial_shops: i64,
    pub has_ads_after: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PlanView {
    pub plan: PlanKind,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub is_over: bool,
    pub granted: i64,
    pub used_before: i64,
    pub credits_left: i64,
    pub posts_left: i64,
    pub post_credits: i64,
    pub video_credits: i64,
    pub carousel_credits: i64,
    pub work: Vec<WorkCredits>,
    pub can_pay: bool,
    pub subscription: Option<SubscriptionView>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SourceState {
    Open,
    #[default]
    Closed,
}

impl SourceState {
    fn build<T>(service: Option<&T>) -> Self {
        service.map_or(Self::Closed, |_| Self::Open)
    }
}

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct OpenFeatures {
    pub can_write: bool,
    pub has_plan: bool,
    pub is_owner: bool,
    pub plan_end: Option<PlanEnd>,
    pub move_visit: Option<MoveVisit>,
    pub questions: SourceState,
    pub discord: SourceState,
}

pub async fn load_features(state: &AppState, signed_in: &SignedIn) -> OpenFeatures {
    let has_plan = state.marketing.credits.is_some() && !state.accounts.is_team(&signed_in.person);
    let is_owner = signed_in.role == MemberRole::Owner;
    let plan_end = if has_plan {
        let found = find_plan_end(state, signed_in.tenant.id).await;
        let found = found.map(|end| end.map(|end| if is_owner { end } else { PlanEnd::Seen }));
        found.unwrap_or_else(|error| {
            tracing::warn!(%error, "The end of a plan was not read.");
            None
        })
    } else {
        None
    };
    OpenFeatures {
        can_write: state.marketing.posts.service.is_some(),
        has_plan,
        is_owner,
        plan_end,
        move_visit: find_move_visit(state, signed_in).await,
        questions: SourceState::build(state.marketing.questions.service.as_ref()),
        discord: SourceState::build(state.accounts.discord.as_ref()),
    }
}

pub fn find_credits<'a>(state: &'a AppState, member: &WorkspaceMember) -> Option<&'a CreditSetup> {
    state.marketing.credits.as_ref().filter(|_| member.has_plan)
}

impl PlanView {
    #[must_use]
    pub fn build_for(self, role: MemberRole) -> Self {
        if role == MemberRole::Owner {
            return self;
        }
        Self {
            can_pay: false,
            subscription: None,
            ..self
        }
    }
}

impl CreditSetup {
    pub async fn load_book(&self, workspace_id: Uuid) -> Result<CreditBook, DomainError> {
        let first = self.rules.build_trial(Utc::now());
        let period = self.repository.load_period(workspace_id, &first).await?;
        let uses = self.repository.list_uses(period.id).await?;
        Ok(CreditBook { period, uses })
    }

    async fn load_subscription(
        &self,
        workspace_id: Uuid,
    ) -> Result<Option<SubscriptionView>, DomainError> {
        let Some(billing) = &self.billing else {
            return Ok(None);
        };
        let open = billing.load_open(workspace_id).await?;
        Ok(open.map(|row| build_subscription_view(&billing.prices, row)))
    }

    pub async fn load_view(&self, workspace_id: Uuid) -> Result<PlanView, DomainError> {
        let book = self.load_book(workspace_id).await?;
        let subscription = self.load_subscription(workspace_id).await?;
        let now = Utc::now();
        let credits_left = book.count_left(now);
        let is_over = book.period.is_over(now);
        Ok(PlanView {
            plan: book.period.plan,
            starts_at: book.period.starts_at,
            ends_at: book.period.ends_at,
            is_over,
            granted: book.period.granted + book.period.used_before,
            used_before: book.period.used_before,
            credits_left,
            posts_left: if is_over {
                0
            } else {
                credits_left / self.rules.post.max(1)
            },
            post_credits: self.rules.post,
            video_credits: self.rules.video,
            carousel_credits: self.rules.carousel,
            work: book.list_work(now),
            can_pay: self.billing.is_some(),
            subscription,
        })
    }

    pub async fn take_credits(
        &self,
        workspace_id: Uuid,
        (work, hold): (WorkKind, Duration),
    ) -> Result<Uuid, DomainError> {
        let book = self.load_book(workspace_id).await?;
        let (now, price) = (Utc::now(), self.rules.get_price(work));
        if book.period.is_over(now) {
            let line = match book.period.plan {
                PlanKind::Trial => TRIAL_OVER,
                PlanKind::Starter | PlanKind::Pro => PLAN_OVER,
            };
            return Err(DomainError::QuotaExceeded(line.to_string()));
        }
        let wanted = book.period.build_use((work, price), now + hold);
        let repository = &self.repository;
        if repository.try_take_credits(workspace_id, &wanted).await? {
            return Ok(wanted.id);
        }
        let left = self.load_book(workspace_id).await?.count_left(now);
        Err(DomainError::QuotaExceeded(format!(
            "This needs {price} credits. You have {left}."
        )))
    }
}

pub async fn save_work_end(state: &AppState, (use_id, is_done): (Option<Uuid>, bool)) {
    let (Some(id), Some(credits)) = (use_id, &state.marketing.credits) else {
        return;
    };
    if let Err(error) = credits.repository.save_use_end(id, is_done).await {
        tracing::error!(%id, %error, "The end of a credit use was not saved.");
    }
}

#[utoipa::path(get, path = "/api/v1/credits", tag = "Plans", security(("api_key" = [])),
    responses((status = 200, body = PlanView), (status = 404, description = "This workspace has no plan")))]
pub async fn get_plan(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<PlanView>> {
    let credits = find_credits(&state, &member);
    let credits = credits.ok_or_else(|| DomainError::NotFound(PLANS_CLOSED.to_string()))?;
    let view = credits.load_view(member.workspace_id).await?;
    Ok(Json(view.build_for(member.role)))
}
