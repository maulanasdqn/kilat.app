use chrono::Utc;
use kilat_core::domain::account::{MemberRole, SignedIn};
use kilat_core::domain::credit::PlanKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_offer::{PlanOffer, TRIAL_BRANDS};
use kilat_core::domain::yes_rule::YesRule;
use serde::Serialize;
use uuid::Uuid;

use super::marketing::post_review::rule::find_open_rule;
use super::AppState;

#[derive(Debug, Clone, Copy, Serialize, utoipa::ToSchema)]
pub struct BrandLimit {
    pub plan: PlanKind,
    pub brands: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PostRight {
    #[default]
    Free,
    AfterYes,
}

impl PostRight {
    fn build(yes: YesRule, role: MemberRole) -> Self {
        if yes.has_duty(role) {
            Self::AfterYes
        } else {
            Self::Free
        }
    }
}

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct OpenBrand {
    pub brand_name: Option<String>,
    pub brand_color: Option<String>,
    pub brand_count: usize,
    pub extra_brand_id: Option<Uuid>,
    pub is_waiting: bool,
    pub has_time_zone: bool,
    pub has_team_page: bool,
    pub post_right: PostRight,
    pub limit: Option<BrandLimit>,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandOffer {
    pub currency: String,
    #[serde(flatten)]
    pub offer: PlanOffer,
}

pub struct BrandRoom {
    pub max: i64,
    pub credits_left: Option<i64>,
    pub offer: Option<BrandOffer>,
    pub limit: Option<BrandLimit>,
}

async fn load_limit(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Option<BrandLimit>, DomainError> {
    let credits = state.marketing.credits.as_ref();
    let Some(billing) = credits.and_then(|credits| credits.billing.as_ref()) else {
        return Ok(None);
    };
    let open = billing.load_open(workspace_id).await?;
    Ok(open.map(|open| BrandLimit {
        plan: open.plan,
        brands: billing.prices.count_brands(open.plan),
    }))
}

pub async fn load_open_brand(
    state: &AppState,
    signed_in: &SignedIn,
) -> Result<OpenBrand, DomainError> {
    let (id, person_id) = (signed_in.tenant.id, signed_in.person.id);
    let (ids, brand, wait) = tokio::try_join!(
        state.accounts.brands.list_own_brands(person_id),
        state.marketing.brands.find_brand(id),
        state.accounts.waits.find_brand_wait(id),
    )?;
    let rule = find_open_rule(state, (id, brand.yes_rule)).await?;
    let is_waiting = wait.is_some_and(|from| from <= Utc::now());
    let limit = if is_waiting {
        load_limit(state, find_first_brand(state, id).await?).await?
    } else {
        None
    };
    Ok(OpenBrand {
        has_time_zone: brand.time_zone.is_some(),
        post_right: PostRight::build(rule, signed_in.role),
        has_team_page: state.accounts.can_invite() || signed_in.role == MemberRole::Editor,
        brand_color: brand.details.colors.into_iter().next(),
        brand_name: Some(brand.details.name).filter(|name| !name.is_empty()),
        brand_count: ids.len(),
        is_waiting,
        limit,
        extra_brand_id: Some(id).filter(|id| ids.first() != Some(id)),
    })
}

pub async fn find_first_brand(state: &AppState, workspace_id: Uuid) -> Result<Uuid, DomainError> {
    let brands = &state.accounts.brands;
    let own = brands.list_account_brands(workspace_id).await?;
    Ok(own.into_iter().next().unwrap_or(workspace_id))
}

pub async fn load_room(
    state: &AppState,
    signed_in: &SignedIn,
    count: i64,
) -> Result<BrandRoom, DomainError> {
    let credits = state.marketing.credits.as_ref();
    let credits = credits.filter(|_| !state.accounts.is_team(&signed_in.person));
    let Some(credits) = credits else {
        return Ok(BrandRoom {
            max: TRIAL_BRANDS,
            credits_left: None,
            offer: None,
            limit: None,
        });
    };
    let now = Utc::now();
    let book = credits.load_book(signed_in.tenant.id).await?;
    let credits_left = Some(book.count_left(now));
    let Some(billing) = &credits.billing else {
        return Ok(BrandRoom {
            max: TRIAL_BRANDS,
            credits_left,
            offer: None,
            limit: None,
        });
    };
    let prices = &billing.prices;
    let limit = load_limit(state, signed_in.tenant.id).await?;
    let max = limit.map_or(TRIAL_BRANDS, |limit| limit.brands);
    let offer = prices.find_more_brands(count.max(max));
    Ok(BrandRoom {
        max,
        credits_left,
        limit,
        offer: offer.map(|offer| BrandOffer {
            currency: prices.currency.clone(),
            offer: offer.clone(),
        }),
    })
}
